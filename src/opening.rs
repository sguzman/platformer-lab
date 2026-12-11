//! Replaceable opening scene sequence; no final canon or general quest engine.
use crate::{
    Player,
    refuge::{FLOOR, Refuge, Site},
    room::{Event, Input, TOOL_X, ToolStudy, test_route},
};
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Beat {
    #[default]
    Home,
    Friction,
    Request,
    Ready,
    Travel,
    Return,
    Repaired,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Opening {
    pub beat: Beat,
    pub refuge: Refuge,
    pub tool: ToolStudy,
}
impl Opening {
    pub fn player(&self) -> Player {
        if self.beat == Beat::Travel {
            self.tool.room.player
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
            Beat::Return => Beat::Repaired,
            Beat::Repaired => Beat::Repaired,
        };
    }
    pub fn step(&mut self, input: Input) -> Event {
        if input.reset {
            *self = Self::default();
            return Event::Reset;
        }
        if self.beat == Beat::Travel {
            let event = self.tool.step(input);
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
