//! Small headless movement experiment, not a game engine.
//! World units: pixels, seconds, positive y down. One fixed 120 Hz tick.

pub mod opening;
pub mod refuge;
pub mod room;

pub const DT: f32 = 1.0 / 120.0;
const SPEED: f32 = 220.0;
const ACCEL: f32 = 1800.0;
const GRAVITY: f32 = 1400.0;
const JUMP: f32 = 490.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub grounded: bool,
}

impl Player {
    pub fn on_floor(x: f32, floor_y: f32) -> Self {
        Self {
            x,
            y: floor_y,
            vx: 0.0,
            vy: 0.0,
            grounded: true,
        }
    }

    /// Flat-floor test fixture. Pass a jump edge, not a held button.
    /// Platform/wall collisions belong to the next playable-room gate.
    pub fn tick(&mut self, axis: f32, jump_pressed: bool, floor_y: f32) {
        let target = axis.clamp(-1.0, 1.0) * SPEED;
        self.vx += (target - self.vx).clamp(-ACCEL * DT, ACCEL * DT);
        if self.grounded && jump_pressed {
            self.vy = -JUMP;
            self.grounded = false;
        }
        self.vy += GRAVITY * DT;
        self.x += self.vx * DT;
        self.y += self.vy * DT;
        if self.y >= floor_y {
            self.y = floor_y;
            self.vy = 0.0;
            self.grounded = true;
        } else {
            self.grounded = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accelerates_and_stops() {
        let mut p = Player::on_floor(0.0, 100.0);
        for _ in 0..120 {
            p.tick(1.0, false, 100.0);
        }
        assert_eq!(p.vx, SPEED);
        assert!(p.x > 180.0);
        for _ in 0..120 {
            p.tick(0.0, false, 100.0);
        }
        assert_eq!(p.vx, 0.0);
        assert_eq!(p.y, 100.0);
    }

    #[test]
    fn jump_lands_and_does_not_double_jump() {
        let mut p = Player::on_floor(0.0, 100.0);
        p.tick(0.0, true, 100.0);
        assert!(!p.grounded && p.vy < 0.0 && p.y < 100.0);
        let velocity = p.vy;
        p.tick(0.0, true, 100.0);
        assert!(p.vy > velocity);
        let mut apex = p.y;
        for _ in 0..120 {
            p.tick(0.0, false, 100.0);
            apex = apex.min(p.y);
        }
        assert!(apex < 30.0);
        assert!(p.grounded);
        assert_eq!(p.y, 100.0);
        assert_eq!(p.vy, 0.0);
    }

    #[test]
    fn input_replay_is_repeatable() {
        let mut a = Player::on_floor(0.0, 100.0);
        let mut b = a;
        for i in 0..360 {
            let axis = if i < 180 { 1.0 } else { -1.0 };
            a.tick(axis, i == 30, 100.0);
            b.tick(axis, i == 30, 100.0);
        }
        assert_eq!(a, b);
    }
}
