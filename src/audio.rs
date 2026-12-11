//! Small queue-fed SDL mixer. Rust owns all sample mixing and event envelopes.
use platformer_lab::room::Event;
use std::{
    f32::consts::TAU,
    fs,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

const RATE: usize = 24_000;
const BLOCK: usize = 512;
const TRACKS: usize = 6;
const FADE_FRAMES: usize = RATE * 2;
const TRACK_NAMES: [&str; TRACKS] = [
    "title",
    "traversal",
    "ambient",
    "brooding",
    "pressure",
    "refuge",
];

#[derive(Clone, Copy)]
pub enum Music {
    Title,
    Traversal,
    Ambient,
    Brooding,
    Pressure,
    Refuge,
}

unsafe extern "C" {
    fn pl_audio_open() -> i32;
    fn pl_audio_start();
    fn pl_audio_queued() -> u32;
    fn pl_audio_queue(samples: *const i16, count: u32) -> i32;
    fn pl_audio_close();
}

#[derive(Clone, Copy)]
pub enum Cue {
    Step,
    Jump,
    Land,
    Reset,
    Exit,
    Menu,
    Recover,
    Deploy,
}

fn wave(path: &Path) -> Option<Vec<[i16; 2]>> {
    let data = fs::read(path).ok()?;
    if data.len() < 48
        || data.len() > 32_000_044
        || &data[..4] != b"RIFF"
        || &data[8..16] != b"WAVEfmt "
        || data[16..24] != [16, 0, 0, 0, 1, 0, 2, 0]
        || u32::from_le_bytes(data[24..28].try_into().ok()?) != RATE as u32
        || &data[32..40] != b"\x04\x00\x10\x00data"
        || u32::from_le_bytes(data[4..8].try_into().ok()?) as usize != data.len() - 8
        || u32::from_le_bytes(data[40..44].try_into().ok()?) as usize != data.len() - 44
        || (data.len() - 44) % 4 != 0
    {
        return None;
    }
    Some(
        data[44..]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|b| {
                [
                    i16::from_le_bytes([b[0], b[1]]),
                    i16::from_le_bytes([b[2], b[3]]),
                ]
            })
            .collect(),
    )
}

fn cue_sample(cue: Cue, age: usize) -> Option<f32> {
    let t = age as f32 / RATE as f32;
    let (duration, hz, gain) = match cue {
        Cue::Step => (0.07, 125.0, 0.025),
        Cue::Jump => (0.13, 180.0, 0.035),
        Cue::Land => (0.15, 85.0, 0.06),
        Cue::Reset => (0.25, 110.0, 0.04),
        Cue::Exit => (0.7, 220.0, 0.055),
        Cue::Menu => (0.09, 330.0, 0.025),
        Cue::Recover => (0.45, 440.0, 0.04),
        Cue::Deploy => (0.32, 145.0, 0.055),
    };
    if t >= duration {
        return None;
    }
    let env = (t / 0.008).min(1.0) * (1.0 - t / duration).powi(3);
    let phase = TAU * hz * t;
    Some(gain * env * (phase.sin() + 0.2 * (phase * 1.5).sin()))
}

struct Mixer {
    tracks: [Vec<[i16; 2]>; TRACKS],
    pos: [usize; TRACKS],
    scene: usize,
    weights: [f32; TRACKS],
    from: [f32; TRACKS],
    fade: usize,
    levels: [u8; 3],
    gains: [f32; 3],
    clock: usize,
    cue: Option<(Cue, usize)>,
}

impl Mixer {
    fn new(tracks: [Vec<[i16; 2]>; TRACKS]) -> Self {
        Self {
            tracks,
            pos: [0; TRACKS],
            scene: 0,
            weights: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            from: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            fade: FADE_FRAMES,
            levels: [60, 25, 70],
            gains: [0.0; 3],
            clock: 0,
            cue: None,
        }
    }

    fn select(&mut self, music: Music) {
        let next = music as usize;
        if next != self.scene {
            self.scene = next;
            self.from = self.weights;
            self.fade = 0;
        }
    }

    fn fill(&mut self, output: &mut [i16]) {
        for frame in output.as_chunks_mut::<2>().0 {
            if self.fade < FADE_FRAMES {
                self.fade += 1;
                let t = self.fade as f32 / FADE_FRAMES as f32;
                let t = t * t * (3.0 - 2.0 * t);
                for (i, weight) in self.weights.iter_mut().enumerate() {
                    *weight = self.from[i] * (1.0 - t) + f32::from(i == self.scene) * t;
                }
            }
            for (gain, level) in self.gains.iter_mut().zip(self.levels) {
                *gain += (f32::from(level) / 100.0 - *gain).clamp(-0.0002, 0.0002);
            }
            let t = (self.clock % (RATE * 40)) as f32 / RATE as f32;
            // Quiet pitched resonance, not broadband static. Loop-periodic.
            let ambience = 0.012 * (TAU * 65.0 * t).sin() * (0.6 + 0.4 * (TAU * t / 20.0).sin());
            let effect = match self.cue {
                Some((cue, age)) => match cue_sample(cue, age) {
                    Some(v) => {
                        self.cue = Some((cue, age + 1));
                        v
                    }
                    None => {
                        self.cue = None;
                        0.0
                    }
                },
                None => 0.0,
            };
            for (channel, value) in frame.iter_mut().enumerate() {
                let music: f32 = self
                    .tracks
                    .iter()
                    .zip(self.pos)
                    .zip(self.weights)
                    .filter(|(_, weight)| *weight > 0.0)
                    .map(|((track, pos), weight)| {
                        track
                            .get(pos)
                            .map_or(0.0, |s| f32::from(s[channel]) / 32768.0)
                            * weight
                    })
                    .sum();
                let v = self.gains[0] * music + self.gains[1] * ambience + self.gains[2] * effect;
                *value = (v.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            }
            for i in 0..TRACKS {
                if !self.tracks[i].is_empty() {
                    self.pos[i] = (self.pos[i] + 1) % self.tracks[i].len();
                }
            }
            self.clock = (self.clock + 1) % (RATE * 40);
        }
    }
}

// SDL queue operations live exclusively on this worker until it is joined.
// The video thread can block indefinitely in a compositor without starving audio.
const TARGET_BYTES: u32 = (BLOCK * 4 * 4) as u32;

#[derive(Default)]
struct Playback {
    stop: AtomicBool,
    blocks: AtomicUsize,
    empty_queue: AtomicUsize,
    failed: AtomicBool,
}

fn feed(mixer: &Mutex<Mixer>, playback: &Playback) {
    let mut samples = [0i16; BLOCK * 2];
    let mut started = false;
    while !playback.stop.load(Ordering::Relaxed) {
        if started && unsafe { pl_audio_queued() } == 0 {
            playback.empty_queue.fetch_add(1, Ordering::Relaxed);
        }
        while unsafe { pl_audio_queued() } < TARGET_BYTES {
            mixer.lock().expect("audio mixer").fill(&mut samples);
            if unsafe { pl_audio_queue(samples.as_ptr(), samples.len() as u32) } == 0 {
                playback.failed.store(true, Ordering::Relaxed);
                eprintln!("audio: queue failed; disabling playback");
                return;
            }
            playback.blocks.fetch_add(1, Ordering::Relaxed);
        }
        if !started {
            unsafe { pl_audio_start() };
            started = true;
        }
        thread::sleep(Duration::from_millis(4));
    }
}

pub struct Audio {
    mixer: Arc<Mutex<Mixer>>,
    playback: Arc<Playback>,
    worker: Option<JoinHandle<()>>,
    step_ticks: u16,
}

impl Audio {
    pub fn new() -> Self {
        let root = std::env::var_os("PL_AUDIO_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| "target/audio-studies".into());
        let tracks = TRACK_NAMES
            .map(|name| wave(&root.join(format!("{name}-study.wav"))).unwrap_or_default());
        if tracks.iter().any(Vec::is_empty) {
            eprintln!("audio: soundtrack candidates unavailable; effects only");
        }
        let open = unsafe { pl_audio_open() != 0 };
        println!(
            "audio-device: {}",
            if open { "ready" } else { "unavailable" }
        );
        let mixer = Arc::new(Mutex::new(Mixer::new(tracks)));
        let playback = Arc::new(Playback::default());
        let worker = if open {
            let shared = Arc::clone(&mixer);
            let state = Arc::clone(&playback);
            match thread::Builder::new()
                .name("platformer-audio".into())
                .spawn(move || feed(&shared, &state))
            {
                Ok(worker) => Some(worker),
                Err(error) => {
                    eprintln!("audio: worker unavailable: {error}");
                    unsafe { pl_audio_close() };
                    None
                }
            }
        } else {
            None
        };
        Self {
            mixer,
            playback,
            worker,
            step_ticks: 0,
        }
    }

    pub fn event(&mut self, event: Event) {
        let cue = match event {
            Event::Jumped => Cue::Jump,
            Event::Landed => Cue::Land,
            Event::Reset => Cue::Reset,
            Event::ReachedExit => Cue::Exit,
            _ => return,
        };
        self.cue(cue);
        self.step_ticks = 0;
    }

    pub fn cue(&mut self, cue: Cue) {
        self.mixer.lock().expect("audio mixer").cue = Some((cue, 0));
    }

    pub fn movement(&mut self, moving: bool) {
        if moving {
            self.step_ticks += 1;
            if self.step_ticks >= 38 {
                let mut mixer = self.mixer.lock().expect("audio mixer");
                if mixer.cue.is_none() {
                    mixer.cue = Some((Cue::Step, 0));
                }
                self.step_ticks = 0;
            }
        } else {
            self.step_ticks = 0;
        }
    }

    pub fn levels(&self) -> [u8; 3] {
        self.mixer.lock().expect("audio mixer").levels
    }

    pub fn set_levels(&mut self, levels: [u8; 3]) {
        self.mixer.lock().expect("audio mixer").levels = levels.map(|v| v.min(100));
    }

    pub fn scene(&mut self, music: Music) {
        self.mixer.lock().expect("audio mixer").select(music);
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.playback.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
            unsafe { pl_audio_close() };
        }
    }
}

pub fn qa() {
    let mut mixer = Mixer::new(std::array::from_fn(|i| {
        vec![[1000 + i as i16 * 1000, -1000 - i as i16 * 1000]; 11]
    }));
    mixer.levels = [100, 0, 0];
    let mut output = [0i16; BLOCK * 2];
    for _ in 0..100 {
        mixer.fill(&mut output);
    }
    assert!((990..=1000).contains(&output[0]));
    for mode in [
        Music::Traversal,
        Music::Ambient,
        Music::Brooding,
        Music::Pressure,
        Music::Refuge,
        Music::Title,
    ] {
        mixer.select(mode);
        let mut prev = output[output.len() - 2];
        for _ in 0..100 {
            mixer.fill(&mut output);
            for frame in output.as_chunks::<2>().0 {
                assert!((i32::from(frame[0]) - i32::from(prev)).abs() <= 2);
                prev = frame[0];
            }
            assert!((mixer.weights.iter().sum::<f32>() - 1.0).abs() < 0.0001);
        }
        let target = 1000 + mode as i16 * 1000;
        assert!((target - 2..=target).contains(&output[0]));
    }
    mixer.select(Music::Pressure);
    mixer.fill(&mut output);
    let previous = output[output.len() - 2];
    mixer.select(Music::Refuge);
    mixer.fill(&mut output);
    assert!((i32::from(output[0]) - i32::from(previous)).abs() <= 2);
    mixer.levels = [0; 3];
    for _ in 0..20 {
        mixer.fill(&mut output);
    }
    assert!(output.iter().all(|v| *v == 0));
    println!("audio-mode-transition-qa-passed");
    for cue in [
        Cue::Step,
        Cue::Jump,
        Cue::Land,
        Cue::Reset,
        Cue::Exit,
        Cue::Menu,
        Cue::Recover,
        Cue::Deploy,
    ] {
        assert_eq!(cue_sample(cue, 0), Some(0.0));
        assert!(cue_sample(cue, 100).is_some());
        assert!(cue_sample(cue, RATE).is_none());
    }
    let mut audio = Audio::new();
    assert!(audio.worker.is_some());
    assert!(
        audio
            .mixer
            .lock()
            .expect("audio mixer")
            .tracks
            .iter()
            .all(|v| !v.is_empty())
    );
    audio.scene(Music::Refuge);
    audio.cue(Cue::Menu);
    audio.set_levels([60, 25, 70]);
    assert_eq!(audio.levels(), [60, 25, 70]);
    // Simulate a blocked render thread: nothing calls into the mixer for 750ms.
    thread::sleep(Duration::from_millis(150));
    let before = audio.playback.blocks.load(Ordering::Relaxed);
    thread::sleep(Duration::from_millis(750));
    let after = audio.playback.blocks.load(Ordering::Relaxed);
    assert!(
        after > before + 15,
        "audio worker stopped feeding while main slept"
    );
    assert!(!audio.playback.failed.load(Ordering::Relaxed));
    assert_eq!(audio.playback.empty_queue.load(Ordering::Relaxed), 0);
    println!("audio-background-qa-passed: {before} -> {after} blocks");
    println!("native-audio-qa-passed");
}
