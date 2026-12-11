//! Native test room. The C bridge only handles SDL window, input and primitives.
mod audio;
mod menu;
mod scene;
mod scenic;
mod settings;

use platformer_lab::{
    DT,
    room::{EXIT, Event, Input, Room, SOLIDS, test_route},
};
use std::{
    ffi::{CString, c_char},
    time::{Duration, Instant},
};

unsafe extern "C" {
    fn pl_open() -> i32;
    fn pl_poll() -> i32;
    fn pl_click(x: *mut f32, y: *mut f32);
    fn pl_rect(x: f32, y: f32, w: f32, h: f32, rgba: u32);
    fn pl_clear(rgba: u32);
    fn pl_gradient(x: f32, y: f32, w: f32, h: f32, top: u32, bottom: u32);
    fn pl_triangle(ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32, rgba: u32);
    fn pl_present();
    fn pl_title(title: *const c_char);
    fn pl_capture(path: *const c_char) -> i32;
    fn pl_close();
}

struct Display;
impl Display {
    fn open() -> Option<Self> {
        // SDL owns the single main-thread window for the lifetime of Display.
        (unsafe { pl_open() } == 1).then_some(Self)
    }
    fn poll(&self) -> i32 {
        unsafe { pl_poll() }
    }
    fn title(&self, text: &str) {
        let text = CString::new(text).expect("static title");
        unsafe { pl_title(text.as_ptr()) }
    }
    fn capture(&self, path: &str) -> bool {
        let path = CString::new(path).expect("capture path");
        unsafe { pl_capture(path.as_ptr()) == 1 }
    }
}
impl Drop for Display {
    fn drop(&mut self) {
        unsafe { pl_close() }
    }
}
fn rect(x: f32, y: f32, w: f32, h: f32, color: u32) {
    unsafe { pl_rect(x, y, w, h, color) }
}
fn draw(room: &Room, time: f32, study: scenic::Study) {
    unsafe { pl_clear(0x000000ff) }
    scenic::background(
        study,
        rect,
        |a, b, c, color| unsafe { pl_triangle(a.0, a.1, b.0, b.1, c.0, c.1, color) },
        |x, y, w, h, top, bottom| unsafe { pl_gradient(x, y, w, h, top, bottom) },
        room.player.x,
    );
    let [ground, edge, face] = study.palette();
    for r in SOLIDS {
        rect(r.x, r.y, r.w, r.h, ground);
        rect(r.x, r.y, r.w, 2.0, edge);
        rect(r.x, r.y + 2.0, r.w, 7.0, face);
    }
    rect(EXIT.x, EXIT.y, EXIT.w, EXIT.h, 0x172938ff);
    rect(
        EXIT.x + 3.0,
        EXIT.y + 4.0,
        EXIT.w - 6.0,
        EXIT.h - 4.0,
        0x78d6e51c,
    );
    rect(EXIT.x + 2.0, EXIT.y + 2.0, 2.0, EXIT.h - 2.0, 0x78d6e5b0);
    rect(EXIT.x + 2.0, EXIT.y + 2.0, EXIT.w - 4.0, 2.0, 0x78d6e5ff);
    let p = room.player;
    scene::player(rect, p.x, p.y, p.vx, p.grounded, time);
    if room.complete {
        rect(EXIT.x, EXIT.y, EXIT.w, EXIT.h, 0x78d6e580);
    }
}
fn report(event: Event) {
    if event != Event::None {
        println!("movement-event: {event:?}");
    }
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|s| s == "--qa-audio") {
        audio::qa();
        return;
    }
    let study =
        args.iter()
            .find_map(|s| s.strip_prefix("--study="))
            .map_or(scenic::Study::Original, |s| {
                scenic::Study::parse(s).unwrap_or_else(|| {
                    eprintln!("Unknown scenic study: {s}");
                    std::process::exit(2);
                })
            });
    let traversal_music = match args.iter().find_map(|s| s.strip_prefix("--music=")) {
        Some("ambient") => audio::Music::Ambient,
        Some("brooding") => audio::Music::Brooding,
        Some("pressure") => audio::Music::Pressure,
        Some("refuge") => audio::Music::Refuge,
        Some("traversal") => audio::Music::Traversal,
        Some(value) => {
            eprintln!("Unknown music study: {value}");
            std::process::exit(2);
        }
        None => match study {
            scenic::Study::Original => audio::Music::Traversal,
            scenic::Study::Cobalt => audio::Music::Ambient,
            scenic::Study::Violet => audio::Music::Brooding,
            scenic::Study::Refuge => audio::Music::Refuge,
        },
    };
    let qa = args.iter().any(|s| s == "--qa-route");
    let Some(display) = Display::open() else {
        std::process::exit(1);
    };
    let mut room = Room::default();
    if args.iter().any(|s| s == "--qa-scenic") {
        draw(&room, 0.0, study);
        assert!(display.capture("artifacts/scenic.bmp"));
        let start = Instant::now();
        for tick in 0..60 {
            room.player.x = 70.0 + tick as f32 * 12.0;
            draw(&room, tick as f32 * DT, study);
            unsafe { pl_present() }
        }
        println!(
            "scenic-qa: {study:?} 60 frames elapsed_ms={}",
            start.elapsed().as_millis()
        );
        return;
    }
    if qa {
        draw(&room, 0.0, study);
        assert!(display.capture("artifacts/room-start.bmp"));
        let mut captured_jump = false;
        for tick in 0..1200 {
            let input = test_route(&room);
            report(room.step(input));
            if !captured_jump && room.player.y < 380.0 && !room.player.grounded {
                draw(&room, tick as f32 * DT, study);
                assert!(display.capture("artifacts/room-jump.bmp"));
                captured_jump = true;
            }
            if room.complete {
                draw(&room, 0.0, study);
                assert!(display.capture("artifacts/room-exit.bmp"));
                unsafe { pl_present() }
                println!("native-route-complete");
                return;
            }
        }
        panic!("test route did not reach exit");
    }
    display.title("Platformer Lab");
    let mut audio = audio::Audio::new();
    let mut menu = menu::Menu::new();
    audio.set_levels(settings::load());
    println!("loaded-levels: {:?}", audio.levels());
    let mut sim_time = 0.0_f32;
    menu.go(menu::Screen::Title);
    if std::env::var_os("PL_MENU_QA").is_some() {
        draw(&room, 0.0, study);
        menu::draw(&menu, audio.levels());
        assert!(display.capture("artifacts/menu-Title.bmp"));
    }
    let mut last = Instant::now();
    let mut accumulator = 0.0_f32;
    let mut jump = false;
    let mut reset = false;
    loop {
        let frame_start = Instant::now();
        let keys = display.poll();
        let previous = menu.screen;
        let action = if keys & 2048 != 0 && keys & (16 | 32) == 0 {
            let (mut x, mut y) = (0.0, 0.0);
            unsafe { pl_click(&mut x, &mut y) };
            menu.pointer(x, y, audio.levels())
        } else {
            menu.input(keys, audio.levels())
        };
        match action {
            menu::Action::Quit => break,
            menu::Action::Restart => {
                room = Room::default();
                sim_time = 0.0;
            }
            menu::Action::Levels(levels) => {
                audio.set_levels(levels);
                settings::save(levels);
                println!("audio-levels: {levels:?}");
            }
            menu::Action::None => {}
        }
        audio.scene(if menu.title_music() {
            audio::Music::Title
        } else {
            traversal_music
        });
        let elapsed = (frame_start - last).as_secs_f32().min(0.1);
        last = frame_start;
        if menu.screen != previous {
            audio.cue(audio::Cue::Menu);
            accumulator = 0.0;
            jump = false;
            reset = false;
        } else if menu.screen == menu::Screen::Playing {
            jump |= keys & 4 != 0;
            reset |= keys & 8 != 0;
            let axis = f32::from((keys & 2 != 0) as u8) - f32::from((keys & 1 != 0) as u8);
            accumulator += elapsed;
            while accumulator >= DT {
                let event = room.step(Input { axis, jump, reset });
                report(event);
                audio.event(event);
                audio.movement(
                    room.player.grounded && room.player.vx.abs() > 20.0 && !room.complete,
                );
                sim_time += DT;
                jump = false;
                reset = false;
                accumulator -= DT;
                if event == Event::ReachedExit {
                    menu.go(menu::Screen::Complete);
                    break;
                }
            }
        }
        draw(&room, sim_time, study);
        menu::draw(&menu, audio.levels());
        if menu.screen != previous && std::env::var_os("PL_MENU_QA").is_some() {
            assert!(display.capture(&format!("artifacts/menu-{:?}.bmp", menu.screen)));
        }
        unsafe { pl_present() }
        // Software renderer fallback should not spin at maximum CPU.
        if let Some(remaining) = Duration::from_millis(8).checked_sub(frame_start.elapsed()) {
            std::thread::sleep(remaining);
        }
    }
}
