//! Original non-canonical pitched audio study; no imported sounds.
use std::{f64::consts::TAU, fs::File, io::{self, BufWriter, Write}, path::Path};
const RATE: u32 = 24_000;
fn tone(phase: f64) -> f64 { (TAU * phase).sin() }
fn render(path: &Path, seconds: u32, title: bool) -> io::Result<()> {
    let frames = RATE * seconds;
    let bytes = frames * 4;
    let mut out = BufWriter::new(File::create(path)?);
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + bytes).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?;
    out.write_all(&2u16.to_le_bytes())?;
    out.write_all(&RATE.to_le_bytes())?;
    out.write_all(&(RATE * 4).to_le_bytes())?;
    out.write_all(&4u16.to_le_bytes())?;
    out.write_all(&16u16.to_le_bytes())?;
    out.write_all(b"data")?;
    out.write_all(&bytes.to_le_bytes())?;
    let period = f64::from(seconds);
    let mut peak = 0.0_f64;
    let mut sum = 0.0_f64;
    let mut first = [0i16; 2];
    let mut last = [0i16; 2];
    let frequencies = if title { [55.0_f64, 82.41, 110.0, 130.81, 164.81, 196.0] }
                      else { [55.0_f64, 73.42, 110.0, 146.83, 164.81, 220.0] };
    for i in 0..frames {
        let t = f64::from(i) / f64::from(RATE);
        let u = t / period;
        let mut stereo = [0.0; 2];
        // Frequencies quantized to complete cycles per loop. Periodic envelopes and pan.
        for (voice, hz) in frequencies.into_iter().enumerate() {
            let cycles = (hz * period).round();
            let v = voice as f64;
            let slow = 0.52 + 0.48 * tone(u * (1.0 + (voice % 3) as f64) + v * 0.17);
            let gain = if voice < 2 { 0.055 } else { 0.023 };
            let phase = cycles * u + 0.12 * tone(u * (2.0 + (voice % 2) as f64) + v * 0.1);
            let wave = tone(phase) + 0.18 * tone(phase * 2.0 + 0.1);
            let pan = 0.5 + 0.22 * tone(u + v * 0.31);
            stereo[0] += gain * slow * wave * (1.0 - pan);
            stereo[1] += gain * slow * wave * pan;
        }
        let interval = if title { 12.0 } else { 16.0 };
        let age = t % interval;
        let index = (t / interval) as usize;
        let notes = if title { [220.0, 261.63, 246.94, 196.0] } else { [196.0, 293.66, 220.0, 164.81] };
        let hz = notes[index % notes.len()];
        let env = (age / 0.12).min(1.0) * (-age / 2.2).exp() * ((interval - age) / 1.0).min(1.0);
        let note = 0.044 * env * (tone(hz * age) + 0.22 * tone(hz * 2.01 * age));
        stereo[0] += note * 0.65;
        stereo[1] += note * 0.85;
        for (c, v) in stereo.into_iter().enumerate() {
            peak = peak.max(v.abs());
            sum += v * v;
            let pcm = (v.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            if i == 0 { first[c] = pcm; }
            last[c] = pcm;
            out.write_all(&pcm.to_le_bytes())?;
        }
    }
    let rms = (sum / f64::from(frames * 2)).sqrt();
    let seam = first.into_iter().zip(last).map(|(a,b)| (i32::from(a)-i32::from(b)).abs()).max().unwrap();
    println!("{} duration={}s peak={peak:.6} rms={rms:.6} seam_pcm={seam}", path.display(), seconds);
    assert!(peak < 0.5 && rms > 0.005 && seam < 200);
    out.flush()
}
// Original four-mode suite. Same tonal centre and motif, distinct arrangement.
#[derive(Clone, Copy)]
enum Mode { Ambient, Brooding, Pressure, Refuge }

fn suite(path: &Path, mode: Mode) -> io::Result<()> {
    let seconds = 96u32;
    let frames = RATE * seconds;
    let bytes = frames * 4;
    let period = f64::from(seconds);
    let mut out = BufWriter::new(File::create(path)?);
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + bytes).to_le_bytes())?;
    out.write_all(b"WAVEfmt ")?;
    out.write_all(&16u32.to_le_bytes())?;
    out.write_all(&1u16.to_le_bytes())?;
    out.write_all(&2u16.to_le_bytes())?;
    out.write_all(&RATE.to_le_bytes())?;
    out.write_all(&(RATE * 4).to_le_bytes())?;
    out.write_all(&4u16.to_le_bytes())?;
    out.write_all(&16u16.to_le_bytes())?;
    out.write_all(b"data")?;
    out.write_all(&bytes.to_le_bytes())?;
    let (frequencies, weights, harmonic, motif_gain, spacing, decay) = match mode {
        Mode::Ambient => ([110.0, 164.81, 220.0, 246.94, 329.63, 440.0], [0.032,0.028,0.021,0.010,0.012,0.004], 0.08, 0.048, 4.0, 1.25),
        Mode::Brooding => ([55.0, 82.41, 110.0, 130.81, 155.56, 220.0], [0.045,0.035,0.025,0.016,0.018,0.010], 0.19, 0.033, 8.0, 2.4),
        Mode::Pressure => ([41.20, 55.0, 58.27, 82.41, 110.0, 116.54], [0.048,0.049,0.032,0.027,0.015,0.014], 0.28, 0.016, 12.0, 3.0),
        Mode::Refuge => ([110.0, 164.81, 220.0, 261.63, 329.63, 392.0], [0.024,0.023,0.016,0.014,0.014,0.008], 0.10, 0.065, 3.0, 0.9),
    };
    let motif = [220.0, 261.63, 246.94, 196.0, 220.0, 329.63, 261.63, 246.94];
    let mut peak = 0.0_f64;
    let mut sum = 0.0_f64;
    let mut first = [0i16; 2];
    let mut last = [0i16; 2];
    for i in 0..frames {
        let t = f64::from(i) / f64::from(RATE);
        let u = t / period;
        let mut stereo = [0.0; 2];
        for (v, hz) in frequencies.into_iter().enumerate() {
            let voice = v as f64;
            let cycle = (hz * period).round();
            let motion = 0.62 + 0.38 * tone(u * (1 + v % 3) as f64 + voice * 0.19);
            let bend = match mode {
                Mode::Pressure => 0.24 * tone(u * 4.0 + voice * 0.13),
                _ => 0.04 * tone(u * 2.0 + voice * 0.17),
            };
            let phase = cycle * u + bend;
            let value = weights[v] * motion * (tone(phase) + harmonic * tone(2.0 * phase + 0.10));
            let pan = 0.5 + 0.18 * tone(u + voice * 0.27);
            stereo[0] += value * (1.0 - pan);
            stereo[1] += value * pan;
        }
        // Shared melodic DNA; vary register, spacing and articulation by mode.
        let step = (t / spacing) as usize;
        let age = t % spacing;
        let envelope = (age / 0.045).min(1.0) * (-age / decay).exp()
            * ((spacing - age) / 0.35).min(1.0);
        let hz = motif[step % motif.len()] * if matches!(mode, Mode::Pressure) { 0.5 } else { 1.0 };
        let ph = hz * age;
        let note = motif_gain * envelope * (tone(ph) + 0.24 * tone(ph * 2.0) + 0.07 * tone(ph * 3.0));
        // Soft delayed reflection, bounded by each phrase envelope, no noise layer.
        let echo_age = (age - 0.21).max(0.0);
        let echo = 0.16 * motif_gain * (echo_age / 0.05).min(1.0)
            * (-echo_age / decay).exp() * ((spacing - age) / 0.35).min(1.0)
            * tone(hz * echo_age);
        stereo[0] += note * 0.72 + echo;
        stereo[1] += note * 0.79 - echo * 0.35;
        for (c, v) in stereo.into_iter().enumerate() {
            peak = peak.max(v.abs());
            sum += v * v;
            let pcm = (v.clamp(-1.0, 1.0) * 32767.0).round() as i16;
            if i == 0 { first[c] = pcm; }
            last[c] = pcm;
            out.write_all(&pcm.to_le_bytes())?;
        }
    }
    let rms = (sum / f64::from(frames * 2)).sqrt();
    let seam = first.into_iter().zip(last).map(|(a,b)| (i32::from(a)-i32::from(b)).abs()).max().unwrap();
    println!("{} duration={}s peak={peak:.6} rms={rms:.6} seam_pcm={seam}", path.display(), seconds);
    assert!(peak < 0.5 && rms > 0.005 && seam < 200);
    out.flush()
}

fn main() -> io::Result<()> {
    let root = std::env::args_os().nth(1).expect("output directory");
    let root = Path::new(&root);
    std::fs::create_dir_all(root)?;
    render(&root.join("title-study.wav"), 96, true)?;
    render(&root.join("traversal-study.wav"), 128, false)?;
    for (name, mode) in [("ambient", Mode::Ambient), ("brooding", Mode::Brooding), ("pressure", Mode::Pressure), ("refuge", Mode::Refuge)] {
        suite(&root.join(format!("{name}-study.wav")), mode)?;
    }
    Ok(())
}
