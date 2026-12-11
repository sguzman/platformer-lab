//! Replaceable opening scene sequence; no final canon or general quest engine.
use crate::{
    Player,
    refuge::{FLOOR, Refuge, Site},
    room::{Event, Input, Room, TOOL_X, ToolStudy, test_route, vista_route},
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Beat {
    #[default]
    Home,
    Friction,
    Request,
    Ready,
    Travel,
    Vista,
    Return,
    Repaired,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Opening {
    pub beat: Beat,
    pub refuge: Refuge,
    pub tool: ToolStudy,
    pub vista: Room,
    pub extended: bool,
}
impl Opening {
    pub fn extended() -> Self {
        Self {
            extended: true,
            ..Self::default()
        }
    }
    pub fn player(&self) -> Player {
        if self.beat == Beat::Travel {
            self.tool.room.player
        } else if self.beat == Beat::Vista {
            self.vista.player
        } else {
            self.refuge.player
        }
    }
    pub fn can_interact(&self) -> bool {
        if self.beat == Beat::Travel {
            let p = self.player();
            return p.grounded
                && ((!self.tool.acquired && (p.x - TOOL_X).abs() <= 45.0)
                    || (self.tool.acquired && (470.0..=535.0).contains(&p.x)));
        }
        matches!(
            (self.beat, self.refuge.nearby()),
            (Beat::Home | Beat::Friction, Some(Site::Welcome))
                | (Beat::Request | Beat::Return, Some(Site::Hearth))
                | (Beat::Ready, Some(Site::Gate))
        )
    }
    pub fn interact(&mut self) {
        if !self.can_interact() {
            return;
        }
        self.beat = match self.beat {
            Beat::Home => Beat::Friction,
            Beat::Friction => Beat::Request,
            Beat::Request => Beat::Ready,
            Beat::Ready => Beat::Travel,
            Beat::Travel => {
                self.tool.interact();
                Beat::Travel
            }
            Beat::Vista => Beat::Vista,
            Beat::Return => Beat::Repaired,
            Beat::Repaired => Beat::Repaired,
        };
    }
    pub fn step(&mut self, input: Input) -> Event {
        if input.reset {
            *self = if self.extended {
                Self::extended()
            } else {
                Self::default()
            };
            return Event::Reset;
        }
        if self.beat == Beat::Travel {
            let event = self.tool.step(input);
            if event == Event::ReachedExit {
                if self.extended {
                    self.beat = Beat::Vista;
                } else {
                    self.beat = Beat::Return;
                    self.refuge.player = Player::on_floor(810.0, FLOOR);
                }
                return Event::None;
            }
            event
        } else if self.beat == Beat::Vista {
            let event = self.vista.step_vista(input);
            if event == Event::ReachedExit {
                self.beat = Beat::Return;
                self.refuge.player = Player::on_floor(810.0, FLOOR);
                return Event::None;
            }
            event
        } else {
            self.refuge.step(input)
        }
    }
    /// Deterministic replay, using the same interact and physics paths as live play.
    pub fn replay_input(&mut self) -> Input {
        if self.can_interact() && (self.beat != Beat::Travel || !self.tool.deployed) {
            self.interact();
            return Input::default();
        }
        let axis = match self.beat {
            Beat::Home | Beat::Friction | Beat::Request | Beat::Ready => 1.0,
            Beat::Return => -1.0,
            Beat::Repaired => 0.0,
            Beat::Vista => return vista_route(&self.vista),
            Beat::Travel => {
                let mut input = test_route(&self.tool.room);
                if self.tool.deployed && self.player().x > 470.0 {
                    input.jump = false;
                }
                return input;
            }
        };
        Input {
            axis,
            ..Input::default()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extended_opening_preserves_tool_after_vista_fall_and_repairs() {
        let mut a = Opening::extended();
        for _ in 0..2400 {
            let input = a.replay_input();
            assert_ne!(a.step(input), Event::Reset);
            if a.beat == Beat::Vista {
                break;
            }
        }
        assert_eq!(a.beat, Beat::Vista);
        assert!(a.tool.acquired && a.tool.deployed);
        let tool = a.tool;
        assert!((0..600).any(|_| a.step(Input {
            axis: 1.0,
            ..Input::default()
        }) == Event::Reset));
        assert_eq!(a.beat, Beat::Vista);
        assert_eq!(a.vista, Room::default());
        assert_eq!(a.tool, tool);
        for _ in 0..2400 {
            let input = a.replay_input();
            assert_ne!(a.step(input), Event::Reset);
            if a.beat == Beat::Repaired {
                break;
            }
        }
        assert_eq!(a.beat, Beat::Repaired);
        assert_eq!(a.tool, tool);
        a.step(Input {
            reset: true,
            ..Input::default()
        });
        assert_eq!(a, Opening::extended());
    }

    #[test]
    fn full_opening_replays_and_repairs() {
        let mut a = Opening::default();
        let mut b = a;
        a.interact();
        assert_eq!(a, b);
        let mut seen = vec![a.beat];
        for _ in 0..2400 {
            let ia = a.replay_input();
            let ib = b.replay_input();
            assert_eq!(a.step(ia), b.step(ib));
            assert_eq!(a, b);
            if seen.last() != Some(&a.beat) {
                seen.push(a.beat);
            }
            if a.beat == Beat::Repaired {
                break;
            }
        }
        assert_eq!(
            seen,
            vec![
                Beat::Home,
                Beat::Friction,
                Beat::Request,
                Beat::Ready,
                Beat::Travel,
                Beat::Return,
                Beat::Repaired
            ]
        );
        assert!(a.tool.acquired && a.tool.deployed);
        a.step(Input {
            reset: true,
            ..Input::default()
        });
        assert_eq!(a, Opening::default());
    }
}
