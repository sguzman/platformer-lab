//! Native test room. The C bridge only handles SDL window, input and primitives.
mod audio;
mod scene;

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
    fn pl_rect(x: f32, y: f32, w: f32, h: f32, rgba: u32);
    fn pl_clear(rgba: u32);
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
fn draw(room: &Room, time: f32) {
    unsafe { pl_clear(0x13212eff) }
    scene::background(
        rect,
        |a, b, c, color| unsafe { pl_triangle(a.0, a.1, b.0, b.1, c.0, c.1, color) },
        room.player.x,
    );
    for r in SOLIDS {
        rect(r.x, r.y, r.w, r.h, 0x080f18ff);
        rect(r.x, r.y, r.w, 2.0, 0x68859aff);
        rect(r.x, r.y + 2.0, r.w, 7.0, 0x22394bff);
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
    let qa = args.iter().any(|s| s == "--qa-route");
    let Some(display) = Display::open() else {
        std::process::exit(1);
    };
    let mut room = Room::default();
    if qa {
        draw(&room, 0.0);
        assert!(display.capture("artifacts/room-start.bmp"));
        let mut captured_jump = false;
        for tick in 0..1200 {
            let input = test_route(&room);
            report(room.step(input));
            if !captured_jump && room.player.y < 380.0 && !room.player.grounded {
                draw(&room, tick as f32 * DT);
                assert!(display.capture("artifacts/room-jump.bmp"));
                captured_jump = true;
            }
            if room.complete {
                draw(&room, 0.0);
                assert!(display.capture("artifacts/room-exit.bmp"));
                unsafe { pl_present() }
                println!("native-route-complete");
                return;
            }
        }
        panic!("test route did not reach exit");
    }
    display.title("Platformer Lab | A/D or arrows: move | Space: jump | R: reset | Esc: close");
    let mut audio = audio::Audio::new();
    let start = Instant::now();
    let mut last = start;
    let mut accumulator = 0.0_f32;
    let mut jump = false;
    let mut reset = false;
    loop {
        let frame_start = Instant::now();
        let keys = display.poll();
        if keys & 16 != 0 {
            break;
        }
        jump |= keys & 4 != 0;
        reset |= keys & 8 != 0;
        let axis = f32::from((keys & 2 != 0) as u8) - f32::from((keys & 1 != 0) as u8);
        accumulator += (frame_start - last).as_secs_f32().min(0.1);
        last = frame_start;
        while accumulator >= DT {
            let event = room.step(Input { axis, jump, reset });
            report(event);
            audio.event(event);
            audio.movement(room.player.grounded && room.player.vx.abs() > 20.0 && !room.complete);
            if event == Event::ReachedExit {
                display.title("Platformer Lab | Exit reached | R: reset | Esc: close");
            } else if event == Event::Reset {
                display.title(
                    "Platformer Lab | A/D or arrows: move | Space: jump | R: reset | Esc: close",
                );
            }
            jump = false;
            reset = false;
            accumulator -= DT;
        }
        audio.pump();
        draw(&room, start.elapsed().as_secs_f32());
        unsafe { pl_present() }
        // Software renderer fallback should not spin at maximum CPU.
        if let Some(remaining) = Duration::from_millis(8).checked_sub(frame_start.elapsed()) {
            std::thread::sleep(remaining);
        }
    }
}
