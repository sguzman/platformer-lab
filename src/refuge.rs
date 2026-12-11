//! Safe non-canonical communal space and reversible doorway.
use crate::{
    Player,
    room::{Event, Input},
};
pub const FLOOR: f32 = 440.0;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    Welcome,
    Hearth,
    Gate,
}
impl Site {
    pub fn x(self) -> f32 {
        match self {
            Self::Welcome => 220.0,
            Self::Hearth => 490.0,
            Self::Gate => 890.0,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Refuge {
    pub player: Player,
    pub outside: bool,
    pub message: Option<Site>,
}
impl Default for Refuge {
    fn default() -> Self {
        Self {
            player: Player::on_floor(70.0, FLOOR),
            outside: false,
            message: None,
        }
    }
}
impl Refuge {
    pub fn nearby(&self) -> Option<Site> {
        let sites: &[Site] = if self.outside {
            &[Site::Gate]
        } else {
            &[Site::Welcome, Site::Hearth, Site::Gate]
        };
        sites
            .iter()
            .copied()
            .find(|s| (self.player.x - self.site_x(*s)).abs() <= 65.0 && self.player.grounded)
    }
    pub fn site_x(&self, site: Site) -> f32 {
        if self.outside && site == Site::Gate {
            70.0
        } else {
            site.x()
        }
    }
    pub fn interact(&mut self) {
        match self.nearby() {
            Some(Site::Gate) => {
                self.outside = !self.outside;
                self.player = Player::on_floor(if self.outside { 150.0 } else { 810.0 }, FLOOR);
                self.message = None;
            }
            site => self.message = if self.message == site { None } else { site },
        }
    }
    pub fn step(&mut self, input: Input) -> Event {
        if input.reset {
            *self = Self::default();
            return Event::Reset;
        }
        let grounded = self.player.grounded;
        self.player.tick(input.axis, input.jump, FLOOR);
        let clamped = self.player.x.clamp(8.0, 952.0);
        if clamped != self.player.x {
            self.player.x = clamped;
            self.player.vx = 0.0;
        }
        if self.message.is_some() && self.nearby() != self.message {
            self.message = None;
        }
        if grounded && !self.player.grounded {
            Event::Jumped
        } else if !grounded && self.player.grounded {
            Event::Landed
        } else {
            Event::None
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe_floor_and_optional_interaction_roundtrip() {
        let mut r = Refuge::default();
        r.interact();
        assert_eq!(r.message, None);
        for _ in 0..80 {
            assert_ne!(
                r.step(Input {
                    axis: 1.0,
                    ..Input::default()
                }),
                Event::Reset
            );
        }
        assert_eq!(r.nearby(), Some(Site::Welcome));
        r.interact();
        assert_eq!(r.message, Some(Site::Welcome));
        r.interact();
        assert_eq!(r.message, None);
        for _ in 0..600 {
            r.step(Input {
                axis: 1.0,
                ..Input::default()
            });
        }
        assert_eq!(r.player.x, 952.0);
        assert_eq!(r.nearby(), Some(Site::Gate));
        r.interact();
        assert!(r.outside);
        assert_eq!(r.nearby(), None);
        for _ in 0..200 {
            r.step(Input {
                axis: -1.0,
                ..Input::default()
            });
        }
        r.interact();
        assert!(!r.outside);
        assert_eq!(r.player.x, 810.0);
        assert_eq!(r.message, None);
    }
}
