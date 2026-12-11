//! Replaceable, non-canonical test geometry. No scene or narrative data.
use crate::{ACCEL, DT, GRAVITY, JUMP, Player, SPEED};

pub const WIDTH: f32 = 960.0;
pub const HEIGHT: f32 = 540.0;
pub const HALF_WIDTH: f32 = 8.0;
pub const BODY_HEIGHT: f32 = 26.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}
impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    fn right(self) -> f32 {
        self.x + self.w
    }
    fn bottom(self) -> f32 {
        self.y + self.h
    }
}

pub const SOLIDS: [Rect; 3] = [
    Rect::new(0.0, 440.0, 260.0, 100.0),
    Rect::new(320.0, 420.0, 230.0, 120.0),
    Rect::new(615.0, 440.0, 345.0, 100.0),
];
pub const VISTA_SOLIDS: [Rect; 4] = [
    Rect::new(0.0, 440.0, 250.0, 100.0),
    Rect::new(310.0, 390.0, 190.0, 150.0),
    Rect::new(565.0, 350.0, 165.0, 190.0),
    Rect::new(795.0, 440.0, 165.0, 100.0),
];
pub const BRIDGE: Rect = Rect::new(550.0, 440.0, 65.0, 100.0);
pub const TOOL_X: f32 = 455.0;
pub const EXIT: Rect = Rect::new(894.0, 396.0, 30.0, 44.0);

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub axis: f32,
    pub jump: bool,
    pub reset: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    None,
    Jumped,
    Landed,
    Reset,
    ReachedExit,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub player: Player,
    pub complete: bool,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            player: Player::on_floor(70.0, 440.0),
            complete: false,
        }
    }
}

fn horizontal_overlap(p: &Player, r: Rect) -> bool {
    p.x + HALF_WIDTH > r.x && p.x - HALF_WIDTH < r.right()
}
fn vertical_overlap(p: &Player, r: Rect) -> bool {
    p.y > r.y && p.y - BODY_HEIGHT < r.bottom()
}

impl Room {
    pub fn step(&mut self, input: Input) -> Event {
        self.step_with_bridge(input, false)
    }

    pub fn step_with_bridge(&mut self, input: Input, deployed: bool) -> Event {
        self.step_geometry(input, &SOLIDS, deployed.then_some(BRIDGE))
    }

    pub fn step_vista(&mut self, input: Input) -> Event {
        self.step_geometry(input, &VISTA_SOLIDS, None)
    }

    fn step_geometry(&mut self, input: Input, solids: &[Rect], extra: Option<Rect>) -> Event {
        if input.reset {
            *self = Self::default();
            return Event::Reset;
        }
        if self.complete {
            return Event::None;
        }
        let p = &mut self.player;
        let target = input.axis.clamp(-1.0, 1.0) * SPEED;
        p.vx += (target - p.vx).clamp(-ACCEL * DT, ACCEL * DT);
        let was_grounded = p.grounded;
        let jumped = was_grounded && input.jump;
        if jumped {
            p.vy = -JUMP;
            p.grounded = false;
        }
        // Resolve horizontal motion first. At 120 Hz maximum horizontal displacement
        // is under two pixels, smaller than every solid in this test room.
        let old_x = p.x;
        p.x = (p.x + p.vx * DT).clamp(HALF_WIDTH, WIDTH - HALF_WIDTH);
        if (p.x == HALF_WIDTH && p.vx < 0.0) || (p.x == WIDTH - HALF_WIDTH && p.vx > 0.0) {
            p.vx = 0.0;
        }
        for r in solids.iter().copied().chain(extra) {
            if vertical_overlap(p, r) && horizontal_overlap(p, r) {
                if old_x + HALF_WIDTH <= r.x {
                    p.x = r.x - HALF_WIDTH;
                    p.vx = 0.0;
                } else if old_x - HALF_WIDTH >= r.right() {
                    p.x = r.right() + HALF_WIDTH;
                    p.vx = 0.0;
                }
            }
        }

        // Resolve crossed top/bottom faces, not a final-position overlap alone.
        let old_y = p.y;
        p.vy += GRAVITY * DT;
        let next_y = old_y + p.vy * DT;
        p.y = next_y;
        p.grounded = false;
        for r in solids.iter().copied().chain(extra) {
            if !horizontal_overlap(p, r) {
                continue;
            }
            if p.vy >= 0.0 && old_y <= r.y && next_y >= r.y {
                p.y = p.y.min(r.y);
                p.grounded = true;
            } else if p.vy < 0.0
                && old_y - BODY_HEIGHT >= r.bottom()
                && next_y - BODY_HEIGHT <= r.bottom()
            {
                p.y = p.y.max(r.bottom() + BODY_HEIGHT);
            }
        }
        if p.grounded || p.y != next_y {
            p.vy = 0.0;
        }
        if p.y > HEIGHT + BODY_HEIGHT + 40.0 {
            *self = Self::default();
            return Event::Reset;
        }
        if p.grounded && horizontal_overlap(p, EXIT) && vertical_overlap(p, EXIT) {
            self.complete = true;
            return Event::ReachedExit;
        }
        if jumped {
            Event::Jumped
        } else if !was_grounded && p.grounded {
            Event::Landed
        } else {
            Event::None
        }
    }
}

/// A bounded, reversible tool study, separate from the baseline room.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ToolStudy {
    pub room: Room,
    pub acquired: bool,
    pub deployed: bool,
}
impl ToolStudy {
    pub fn interact(&mut self) {
        let p = self.room.player;
        if !p.grounded || self.room.complete {
            return;
        }
        if !self.acquired && (p.x - TOOL_X).abs() <= 45.0 {
            self.acquired = true;
        } else if self.acquired && (470.0..=535.0).contains(&p.x) {
            self.deployed = !self.deployed;
        }
    }
    pub fn step(&mut self, input: Input) -> Event {
        let event = self.room.step_with_bridge(input, self.deployed);
        if event == Event::Reset {
            *self = Self::default();
        }
        event
    }
}

/// Replay the same room with or without the bridge; return ticks and jumps.
pub fn tool_route(use_tool: bool) -> (ToolStudy, usize, usize) {
    let mut study = ToolStudy::default();
    let mut jumps = 0;
    for tick in 1..=1200 {
        let p = study.room.player;
        if use_tool && !study.acquired && p.grounded && (p.x - TOOL_X).abs() <= 45.0 {
            study.interact();
        }
        if use_tool
            && study.acquired
            && !study.deployed
            && p.grounded
            && (470.0..=535.0).contains(&p.x)
        {
            study.interact();
        }
        let mut input = test_route(&study.room);
        if study.deployed && p.x > 470.0 {
            input.jump = false;
        }
        let event = study.step(input);
        jumps += usize::from(event == Event::Jumped);
        if event == Event::ReachedExit {
            return (study, tick, jumps);
        }
        assert_ne!(event, Event::Reset);
    }
    panic!("tool route did not finish");
}

/// Deterministic input for the stepped exterior segment.
pub fn vista_route(room: &Room) -> Input {
    let p = room.player;
    Input {
        axis: 1.0,
        jump: p.grounded
            && ((215.0..250.0).contains(&p.x)
                || (465.0..500.0).contains(&p.x)
                || (695.0..730.0).contains(&p.x)),
        reset: false,
    }
}

/// Deterministic QA input for this specific test geometry, not a gameplay bot.
pub fn test_route(room: &Room) -> Input {
    let p = room.player;
    Input {
        axis: 1.0,
        jump: p.grounded && ((215.0..260.0).contains(&p.x) || (505.0..550.0).contains(&p.x)),
        reset: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepped_vista_three_jumps_and_local_recovery() {
        let mut room = Room::default();
        assert!((0..600).any(|_| room.step_vista(Input {
            axis: 1.0,
            ..Input::default()
        }) == Event::Reset));
        assert_eq!(room, Room::default());
        let mut jumps = 0;
        for _ in 0..1200 {
            let input = vista_route(&room);
            let e = room.step_vista(input);
            assert_ne!(e, Event::Reset);
            jumps += usize::from(e == Event::Jumped);
            if room.complete {
                break;
            }
        }
        assert!(room.complete);
        assert_eq!(jumps, 3);
    }

    #[test]
    fn bridge_reduces_required_jumps_and_resets() {
        let (baseline, _, before) = tool_route(false);
        let (mut assisted, _, after) = tool_route(true);
        assert!(baseline.room.complete && assisted.room.complete);
        assert_eq!((before, after), (2, 1));
        assert!(assisted.acquired && assisted.deployed);
        assisted.step(Input {
            reset: true,
            ..Input::default()
        });
        assert_eq!(assisted, ToolStudy::default());
    }

    #[test]
    fn bridge_is_reversible_only_at_safe_console() {
        let mut s = ToolStudy::default();
        s.interact();
        assert!(!s.acquired);
        s.room.player = Player::on_floor(TOOL_X, 420.0);
        s.interact();
        assert!(s.acquired);
        s.room.player = Player::on_floor(500.0, 420.0);
        s.interact();
        assert!(s.deployed);
        s.room.player = Player::on_floor(580.0, 440.0);
        s.interact();
        assert!(s.deployed);
        s.room.player = Player::on_floor(500.0, 420.0);
        s.interact();
        assert!(!s.deployed);
    }

    #[test]
    fn two_jumps_reach_exit_and_replay_exactly() {
        let mut a = Room::default();
        let mut b = a;
        let mut jumps = 0;
        let mut lands = 0;
        for _ in 0..1200 {
            let input = test_route(&a);
            let event = a.step(input);
            assert_eq!(event, b.step(input));
            assert_eq!(a, b);
            jumps += usize::from(event == Event::Jumped);
            lands += usize::from(event == Event::Landed);
            if a.complete {
                break;
            }
        }
        assert!(a.complete);
        assert_eq!(jumps, 2);
        assert_eq!(lands, 2);
    }

    #[test]
    fn walking_off_resets_and_manual_reset_clears_completion() {
        let mut room = Room::default();
        assert!((0..500).any(|_| room.step(Input {
            axis: 1.0,
            ..Input::default()
        }) == Event::Reset));
        assert_eq!(room, Room::default());
        room.complete = true;
        assert_eq!(
            room.step(Input {
                reset: true,
                ..Input::default()
            }),
            Event::Reset
        );
        assert_eq!(room, Room::default());
    }

    #[test]
    fn side_wall_does_not_teleport_player_up() {
        let mut room = Room {
            player: Player {
                x: 310.0,
                y: 450.0,
                vx: SPEED,
                vy: 0.0,
                grounded: false,
            },
            complete: false,
        };
        for _ in 0..5 {
            room.step(Input {
                axis: 1.0,
                ..Input::default()
            });
        }
        assert_eq!(room.player.x, 312.0);
        assert!(room.player.y > 450.0);
        assert!(!room.player.grounded);
    }

    #[test]
    fn room_boundary_stops_horizontal_motion() {
        let mut room = Room::default();
        for _ in 0..120 {
            room.step(Input {
                axis: -1.0,
                ..Input::default()
            });
        }
        assert_eq!(room.player.x, HALF_WIDTH);
        assert_eq!(room.player.vx, 0.0);
        assert!(room.player.grounded);
    }
}
