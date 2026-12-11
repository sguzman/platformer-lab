//! Native test room. The C bridge only handles SDL window, input and primitives.
mod audio;
mod menu;
mod scene;
mod scenic;
mod settings;

use platformer_lab::{
    DT,
    opening::{Beat, Opening},
    refuge::{Refuge, Site},
    room::{
        BRIDGE, EXIT, Event, Input, Room, SOLIDS, TOOL_X, ToolStudy, VISTA_SOLIDS, test_route,
        tool_route,
    },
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
thread_local! {
    static LANDING: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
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
        time,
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
    scene::player(rect, p, time, LANDING.with(|v| v.get()));
    if room.complete {
        rect(EXIT.x, EXIT.y, EXIT.w, EXIT.h, 0x78d6e580);
    }
}
fn draw_tool(s: &ToolStudy, time: f32) {
    draw(&s.room, time, scenic::Study::Violet);
    let pulse = (time * 3.0).sin() * 0.5 + 0.5;
    if !s.acquired {
        // A small recovered instrument on a low plinth.
        rect(TOOL_X - 13.0, 414.0, 26.0, 6.0, 0x48394fff);
        rect(TOOL_X - 9.0, 399.0, 18.0, 15.0, 0x30283eff);
        rect(TOOL_X - 7.0, 401.0, 14.0, 11.0, 0xa88b62ff);
        rect(TOOL_X - 4.0, 403.0, 8.0, 6.0, 0xf2d99aff);
        rect(TOOL_X - 2.0, 394.0 - pulse * 3.0, 4.0, 2.0, 0xe3c47aff);
    }
    // Console state is visually distinct even without sound.
    rect(497.0, 402.0, 18.0, 18.0, 0x30283eff);
    rect(495.0, 396.0, 22.0, 8.0, 0x92795aff);
    rect(
        499.0,
        398.0,
        14.0,
        4.0,
        if s.deployed {
            0x8fdbbcff
        } else if s.acquired {
            0xe3c47aff
        } else {
            0x63556aff
        },
    );
    if s.deployed {
        rect(BRIDGE.x, BRIDGE.y, BRIDGE.w, 8.0, 0x514258ff);
        rect(BRIDGE.x, BRIDGE.y, BRIDGE.w, 3.0, 0xe3c47aff);
        rect(BRIDGE.x, BRIDGE.y + 8.0, BRIDGE.w, 4.0, 0x2e253fff);
        for i in 0..5 {
            let x = BRIDGE.x + 4.0 + i as f32 * 12.0;
            rect(x, BRIDGE.y + 12.0, 3.0, 24.0, 0x65536eff);
            rect(x + 3.0, BRIDGE.y + 16.0, 9.0, 2.0, 0x8c7392ff);
        }
        // Dark supporting mass matches the collision extent.
        rect(
            BRIDGE.x,
            BRIDGE.y + 36.0,
            BRIDGE.w,
            BRIDGE.h - 36.0,
            0x342a49ff,
        );
        rect(BRIDGE.x, BRIDGE.y + 36.0, BRIDGE.w, 2.0, 0x65536eff);
    }
    let p = s.room.player;
    scene::player(rect, p, time, LANDING.with(|v| v.get()));
    if s.acquired {
        // Persistent recovered-tool indicator; no general inventory.
        rect(p.x - 7.0, p.y - 16.0, 3.0, 5.0, 0xe3c47aff);
    }
    rect(12.0, 10.0, 670.0, 42.0, 0x161719e0);
    let line = if !s.acquired {
        "RECOVER BRIDGE TOOL - E / X NEAR DEVICE"
    } else if s.deployed {
        "BRIDGE DEPLOYED - E / X AT CONSOLE TO RETRACT"
    } else {
        "TOOL RECOVERED - E / X AT GOLD CONSOLE"
    };
    menu::text(22.0, 20.0, 1.7, line, 0xf4d7b5ff);
}
fn draw_refuge_world(r: &Refuge, time: f32) {
    let study = if r.outside {
        scenic::Study::Cobalt
    } else {
        scenic::Study::Refuge
    };
    unsafe { pl_clear(0x000000ff) }
    scenic::background(
        study,
        rect,
        |a, b, c, color| unsafe { pl_triangle(a.0, a.1, b.0, b.1, c.0, c.1, color) },
        |x, y, w, h, top, bottom| unsafe { pl_gradient(x, y, w, h, top, bottom) },
        r.player.x,
        time,
    );
    let [ground, edge, face] = study.palette();
    rect(0.0, 440.0, 960.0, 100.0, ground);
    rect(0.0, 440.0, 960.0, 2.0, edge);
    rect(0.0, 442.0, 960.0, 7.0, face);
    if !r.outside {
        scene::inhabitant(rect, 220.0, 440.0, time, false);
        scene::inhabitant(rect, 490.0, 440.0, time, true);
        scene::communal_activity(rect, time);
    }
    let gate = r.site_x(Site::Gate);
    rect(gate - 16.0, 394.0, 32.0, 46.0, 0x513e35ff);
    rect(gate - 13.0, 397.0, 26.0, 43.0, 0xd9a56b90);
    let p = r.player;
    scene::player(rect, p, time, LANDING.with(|v| v.get()));
}
fn draw_refuge(r: &Refuge, time: f32) {
    draw_refuge_world(r, time);
    rect(12.0, 10.0, 520.0, 42.0, 0x161719d0);
    menu::text(
        22.0,
        20.0,
        2.0,
        if r.outside {
            "THRESHOLD - RETURN WHEN READY"
        } else {
            "REFUGE - STAY AS LONG AS YOU LIKE"
        },
        0xf4d7b5ff,
    );
    if let Some(site) = r.nearby() {
        rect(235.0, 347.0, 490.0, 53.0, 0x161719ed);
        let line = match site {
            Site::Welcome => "TALK - E / X / CLICK",
            Site::Hearth => "TALK - E / X / CLICK",
            Site::Gate if r.outside => "RETURN - E / X / CLICK",
            Site::Gate => "DEPART - E / X / CLICK",
        };
        menu::text(252.0, 362.0, 2.0, line, 0xf4d7b5ff);
        if let Some(message) = r.message {
            rect(235.0, 291.0, 490.0, 48.0, 0x161719ed);
            menu::text(
                252.0,
                307.0,
                2.0,
                match message {
                    Site::Welcome => "GOOD TO SEE YOU",
                    Site::Hearth => "THERE IS ROOM BY THE LIGHT",
                    Site::Gate => "",
                },
                0xf4d7b5ff,
            );
        }
    }
}
fn draw_vista(room: &Room, time: f32) {
    unsafe { pl_clear(0x000000ff) }
    scenic::background(
        scenic::Study::Cobalt,
        rect,
        |a, b, c, color| unsafe { pl_triangle(a.0, a.1, b.0, b.1, c.0, c.1, color) },
        |x, y, w, h, top, bottom| unsafe { pl_gradient(x, y, w, h, top, bottom) },
        room.player.x,
        time,
    );
    let [ground, edge, face] = scenic::Study::Cobalt.palette();
    for r in VISTA_SOLIDS {
        rect(r.x, r.y, r.w, r.h, ground);
        rect(r.x, r.y, r.w, 2.0, edge);
        rect(r.x, r.y + 2.0, r.w, 7.0, face);
    }
    rect(EXIT.x, EXIT.y, EXIT.w, EXIT.h, 0x172938ff);
    rect(EXIT.x + 3.0, EXIT.y + 3.0, EXIT.w - 6.0, 2.0, 0x78d6e5ff);
    rect(901.0, 418.0, 16.0, 12.0, 0x83daeaff);
    rect(905.0, 421.0, 8.0, 6.0, 0x25475bff);
    scene::player(rect, room.player, time, LANDING.with(|v| v.get()));
    rect(12.0, 10.0, 730.0, 30.0, 0x161719d0);
    menu::text(
        22.0,
        20.0,
        1.5,
        "HIGH TERRACES - JUMP THE STEPS - PART AT FAR DOOR",
        0xf4d7b5ff,
    );
}
fn draw_opening(o: &Opening, time: f32) {
    if o.beat == Beat::Travel {
        draw_tool(&o.tool, time);
        rect(12.0, 55.0, 760.0, 24.0, 0x161719e0);
        menu::text(
            22.0,
            62.0,
            1.4,
            if o.extended {
                "A/D MOVE - SPACE JUMP - NEXT AREA AT FAR DOOR"
            } else {
                "A/D MOVE - SPACE JUMP - PUMP PART AT FAR DOOR"
            },
            0xf4d7b5ff,
        );
        if !o.extended {
            rect(901.0, 418.0, 16.0, 12.0, 0x83daeaff);
            rect(905.0, 421.0, 8.0, 6.0, 0x25475bff);
        }
    } else if o.beat == Beat::Vista {
        draw_vista(&o.vista, time);
    } else {
        draw_refuge_world(&o.refuge, time);
        // Replaceable pump fixture: dry basin versus actual visible flow.
        rect(520.0, 415.0, 36.0, 25.0, 0x453c41ff);
        rect(526.0, 397.0, 8.0, 18.0, 0x9b8c7cff);
        rect(534.0, 397.0, 14.0, 6.0, 0x9b8c7cff);
        if o.beat == Beat::Repaired {
            rect(544.0, 403.0, 4.0, 27.0, 0x96d9eaff);
            rect(523.0, 430.0, 30.0, 7.0, 0x75b6c7ff);
        }
        let p = o.refuge.player;
        scene::player(rect, p, time, LANDING.with(|v| v.get()));
        let (objective, speaker, line) = match o.beat {
            Beat::Home => ("FIND THE WORKER BY THE LEFT HOUSE", "", ""),
            Beat::Friction => (
                "TALK AGAIN TO THE WORKER",
                "MC / WORKER",
                "I COULD FIX THINGS. / WE NEED HANDS IN THE FIELD.",
            ),
            Beat::Request => ("TALK AT THE HEARTH", "WORKER", "THE WATER PUMP HAS FAILED."),
            Beat::Ready => (
                "HEAD TO THE RIGHT GATE",
                "MC",
                "I WANTED TO STUDY. I WILL GO FIND THE PART.",
            ),
            Beat::Return => ("RETURN TO THE PUMP BY THE HEARTH", "", ""),
            Beat::Repaired => (
                "PUMP REPAIRED - EXPLORE OR PAUSE",
                "WORKER",
                "THAT SAVES US HOURS EACH DAY.",
            ),
            Beat::Travel | Beat::Vista => unreachable!(),
        };
        // Compact objective above; dialogue below the walkable ground, not over architecture.
        rect(12.0, 10.0, 560.0, 30.0, 0x161719d0);
        menu::text(22.0, 20.0, 1.5, objective, 0xf4d7b5ff);
        if !speaker.is_empty() {
            rect(20.0, 455.0, 920.0, 66.0, 0x211b22f0);
            rect(20.0, 455.0, 3.0, 66.0, 0xd7aa76ff);
            menu::text(34.0, 465.0, 1.4, speaker, 0xd7aa76ff);
            menu::text(34.0, 488.0, 1.8, line, 0xf4d7b5ff);
        }
    }
    if o.can_interact() {
        rect(235.0, 347.0, 490.0, 40.0, 0x161719b8);
        let prompt = match o.beat {
            Beat::Ready => "DEPART",
            Beat::Return => "REPAIR PUMP",
            Beat::Travel if !o.tool.acquired => "RECOVER TOOL",
            Beat::Travel if o.tool.deployed => "RETRACT BRIDGE",
            Beat::Travel => "DEPLOY BRIDGE",
            _ => "TALK",
        };
        menu::text(
            252.0,
            360.0,
            1.7,
            &format!("{prompt} - E / X / CLICK"),
            0xf4d7b5ff,
        );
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
    let communal = args.iter().any(|s| s == "--communal" || s == "--qa-refuge");
    let technology = args.iter().any(|s| s == "--technology" || s == "--qa-tool");
    let extended = args
        .iter()
        .any(|s| s == "--extended-opening" || s == "--qa-extended-opening");
    let opening_mode = extended || args.iter().any(|s| s == "--opening" || s == "--qa-opening");
    let qa = args.iter().any(|s| s == "--qa-route");
    let Some(display) = Display::open() else {
        std::process::exit(1);
    };
    let mut room = Room::default();
    let mut refuge = Refuge::default();
    let mut tool = ToolStudy::default();
    let mut opening = if extended {
        Opening::extended()
    } else {
        Opening::default()
    };
    if args.iter().any(|s| s == "--qa-extended-opening") {
        let mut crest = false;
        let mut jumps = 0;
        for tick in 0..3600 {
            let previous = opening.beat;
            let input = opening.replay_input();
            let event = opening.step(input);
            assert_ne!(event, Event::Reset);
            if previous == Beat::Vista && event == Event::Jumped {
                jumps += 1;
            }
            if opening.beat == Beat::Vista && previous != Beat::Vista {
                draw_opening(&opening, tick as f32 * DT);
                assert!(display.capture("artifacts/vista-entry.bmp"));
            }
            if opening.beat == Beat::Vista
                && opening.player().grounded
                && opening.player().y == 350.0
                && !crest
            {
                draw_opening(&opening, tick as f32 * DT);
                assert!(display.capture("artifacts/vista-crest.bmp"));
                crest = true;
            }
            if opening.beat == Beat::Repaired {
                assert!(crest && opening.tool.acquired && opening.tool.deployed);
                assert_eq!(jumps, 3);
                draw_opening(&opening, tick as f32 * DT);
                assert!(display.capture("artifacts/vista-repaired.bmp"));
                println!("native-extended-opening-complete vista_jumps={jumps} ticks={tick}");
                return;
            }
        }
        panic!("extended opening replay incomplete");
    }
    if args.iter().any(|s| s == "--qa-opening") {
        draw_opening(&opening, 0.0);
        assert!(display.capture("artifacts/opening-Home.bmp"));
        for tick in 0..2400 {
            let previous = opening.beat;
            let input = opening.replay_input();
            assert_ne!(opening.step(input), Event::Reset);
            if opening.beat != previous {
                draw_opening(&opening, tick as f32 * DT);
                assert!(display.capture(&format!("artifacts/opening-{:?}.bmp", opening.beat)));
                println!("opening-beat: {:?}", opening.beat);
            }
            if opening.beat == Beat::Repaired {
                assert!(opening.tool.acquired && opening.tool.deployed);
                println!("native-opening-complete");
                return;
            }
        }
        panic!("opening replay incomplete");
    }
    if args.iter().any(|s| s == "--qa-technology-detail") {
        let mut shown = ToolStudy::default();
        shown.room.player = platformer_lab::Player::on_floor(455.0, 420.0);
        draw_tool(&shown, 0.0);
        assert!(display.capture("artifacts/technology-discovery.bmp"));
        shown.interact();
        assert!(shown.acquired);
        shown.room.player = platformer_lab::Player::on_floor(500.0, 420.0);
        draw_tool(&shown, 0.0);
        assert!(display.capture("artifacts/technology-recovered.bmp"));
        shown.interact();
        assert!(shown.deployed);
        draw_tool(&shown, 0.0);
        assert!(display.capture("artifacts/technology-deployed.bmp"));
        shown.interact();
        assert!(!shown.deployed);
        println!("native-technology-detail-passed");
        return;
    }
    if args.iter().any(|s| s == "--qa-tool") {
        let (_, before_ticks, before_jumps) = tool_route(false);
        let (after, after_ticks, after_jumps) = tool_route(true);
        assert_eq!((before_jumps, after_jumps), (2, 1));
        draw_tool(&tool, 0.0);
        assert!(display.capture("artifacts/tool-before.bmp"));
        let mut shown = after;
        shown.room.player = platformer_lab::Player::on_floor(580.0, 440.0);
        shown.room.complete = false;
        draw_tool(&shown, 0.0);
        assert!(display.capture("artifacts/tool-after.bmp"));
        println!(
            "tool-qa: before_ticks={before_ticks} before_jumps={before_jumps} after_ticks={after_ticks} after_jumps={after_jumps}"
        );
        return;
    }
    if args.iter().any(|s| s == "--qa-refuge") {
        for _ in 0..80 {
            refuge.step(Input {
                axis: 1.0,
                ..Input::default()
            });
        }
        refuge.interact();
        assert_eq!(refuge.message, Some(Site::Welcome));
        draw_refuge(&refuge, 0.0);
        assert!(display.capture("artifacts/refuge-talk.bmp"));
        for _ in 0..600 {
            refuge.step(Input {
                axis: 1.0,
                ..Input::default()
            });
        }
        refuge.interact();
        assert!(refuge.outside);
        draw_refuge(&refuge, 0.0);
        assert!(display.capture("artifacts/refuge-outside.bmp"));
        for _ in 0..200 {
            refuge.step(Input {
                axis: -1.0,
                ..Input::default()
            });
        }
        refuge.interact();
        assert!(!refuge.outside);
        draw_refuge(&refuge, 0.0);
        assert!(display.capture("artifacts/refuge-return.bmp"));
        println!("native-refuge-roundtrip-passed");
        return;
    }
    if args.iter().any(|s| s == "--qa-character") {
        // Actual renderer pose fixtures, not gameplay replay frames.
        for (name, vx, vy, grounded, landing, time) in [
            ("idle", 0.0, 0.0, true, 0.0, 0.0),
            ("walk", 220.0, 0.0, true, 0.0, 0.08),
            ("rise", 220.0, -300.0, false, 0.0, 0.0),
            ("fall", -220.0, 300.0, false, 0.0, 0.0),
            ("land", 100.0, 0.0, true, 0.12, 0.0),
        ] {
            let mut r = Refuge::default();
            r.player.x = 350.0;
            r.player.vx = vx;
            r.player.vy = vy;
            r.player.grounded = grounded;
            if !grounded {
                r.player.y -= 50.0;
            }
            LANDING.with(|v| v.set(landing));
            draw_refuge_world(&r, time);
            assert!(display.capture(&format!("artifacts/character-{name}.bmp")));
        }
        println!("native-character-poses-passed");
        return;
    }
    if args.iter().any(|s| s == "--qa-community") {
        for (name, time) in [("early", 0.0), ("late", 4.0)] {
            draw_refuge_world(&refuge, time);
            assert!(display.capture(&format!("artifacts/community-{name}.bmp")));
        }
        let mut shown = Opening::default();
        shown.refuge.player.x = 220.0;
        shown.interact();
        assert_eq!(shown.beat, Beat::Friction);
        draw_opening(&shown, 0.0);
        assert!(display.capture("artifacts/community-dialogue.bmp"));
        println!("native-community-passed");
        return;
    }
    if args.iter().any(|s| s == "--qa-environment") {
        for (name, time) in [("early", 0.0), ("late", 9.0)] {
            if matches!(study, scenic::Study::Refuge) {
                draw_refuge_world(&refuge, time);
            } else {
                draw(&room, time, study);
            }
            assert!(display.capture(&format!("artifacts/environment-{name}.bmp")));
        }
        println!("native-environment-passed");
        return;
    }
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
                refuge = Refuge::default();
                tool = ToolStudy::default();
                opening = if extended {
                    Opening::extended()
                } else {
                    Opening::default()
                };
                sim_time = 0.0;
                LANDING.with(|v| v.set(0.0));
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
        } else if opening_mode {
            if opening.beat == Beat::Travel {
                audio::Music::Brooding
            } else if opening.beat == Beat::Vista {
                audio::Music::Ambient
            } else {
                audio::Music::Refuge
            }
        } else if communal {
            if refuge.outside {
                audio::Music::Ambient
            } else {
                audio::Music::Refuge
            }
        } else if technology {
            audio::Music::Brooding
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
            if communal {
                let mut activate = keys & 4096 != 0;
                if keys & 2048 != 0 {
                    let (mut x, mut y) = (0.0, 0.0);
                    unsafe { pl_click(&mut x, &mut y) };
                    activate |= (235.0..725.0).contains(&x) && (347.0..400.0).contains(&y);
                }
                if activate && refuge.nearby().is_some() {
                    refuge.interact();
                    println!(
                        "refuge-interaction: outside={} message={:?}",
                        refuge.outside, refuge.message
                    );
                }
            }
            if opening_mode {
                let mut activate = keys & 4096 != 0;
                if keys & 2048 != 0 {
                    let (mut x, mut y) = (0.0, 0.0);
                    unsafe { pl_click(&mut x, &mut y) };
                    activate |= (235.0..725.0).contains(&x) && (347.0..387.0).contains(&y);
                }
                if activate && opening.can_interact() {
                    let previous_tool = opening.tool;
                    opening.interact();
                    if previous_tool.acquired != opening.tool.acquired {
                        audio.cue(audio::Cue::Recover);
                    } else if previous_tool.deployed != opening.tool.deployed {
                        audio.cue(audio::Cue::Deploy);
                    }
                    println!(
                        "opening-interaction: {:?} acquired={} deployed={}",
                        opening.beat, opening.tool.acquired, opening.tool.deployed
                    );
                }
            }
            if technology && keys & 4096 != 0 {
                let previous_tool = tool;
                tool.interact();
                if previous_tool.acquired != tool.acquired {
                    audio.cue(audio::Cue::Recover);
                } else if previous_tool.deployed != tool.deployed {
                    audio.cue(audio::Cue::Deploy);
                }
            }
            jump |= keys & 4 != 0;
            reset |= keys & 8 != 0;
            let axis = f32::from((keys & 2 != 0) as u8) - f32::from((keys & 1 != 0) as u8);
            accumulator += elapsed;
            while accumulator >= DT {
                let input = Input { axis, jump, reset };
                let event = if opening_mode {
                    let previous_beat = opening.beat;
                    let event = opening.step(input);
                    if previous_beat != opening.beat {
                        println!("opening-beat-live: {:?}", opening.beat);
                    }
                    event
                } else if communal {
                    refuge.step(input)
                } else if technology {
                    tool.step(input)
                } else {
                    room.step(input)
                };
                report(event);
                audio.event(event);
                let p = if opening_mode {
                    opening.player()
                } else if communal {
                    refuge.player
                } else if technology {
                    tool.room.player
                } else {
                    room.player
                };
                audio.movement(p.grounded && p.vx.abs() > 20.0 && (communal || !room.complete));
                LANDING.with(|v| {
                    v.set(if event == Event::Landed {
                        0.12
                    } else if event == Event::Reset {
                        0.0
                    } else {
                        (v.get() - DT).max(0.0)
                    })
                });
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
        if opening_mode {
            draw_opening(&opening, sim_time);
        } else if communal {
            draw_refuge(&refuge, sim_time);
        } else if technology {
            draw_tool(&tool, sim_time);
        } else {
            draw(&room, sim_time, study);
        }
        if (!communal && !technology && !opening_mode) || menu.screen != menu::Screen::Playing {
            menu::draw(&menu, audio.levels());
        }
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
