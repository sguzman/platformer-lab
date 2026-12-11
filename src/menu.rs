//! Non-canonical prototype screens and original bitmap lettering.
use crate::rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Title,
    Playing,
    Pause,
    Settings,
    Complete,
}
pub struct Menu {
    pub screen: Screen,
    pub selected: usize,
    origin: Screen,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    Restart,
    Quit,
    Levels([u8; 3]),
}
impl Menu {
    pub fn new() -> Self {
        Self {
            screen: Screen::Title,
            selected: 0,
            origin: Screen::Title,
        }
    }
    pub fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.selected = 0;
        println!("screen: {screen:?}");
    }
    pub fn title_music(&self) -> bool {
        self.screen == Screen::Title
            || (self.screen == Screen::Settings && self.origin == Screen::Title)
    }
    pub fn pointer(&mut self, x: f32, y: f32, levels: [u8; 3]) -> Action {
        let count = match self.screen {
            Screen::Title => 3,
            Screen::Pause | Screen::Settings => 4,
            Screen::Complete => 2,
            Screen::Playing => return Action::None,
        };
        if !(62.0..448.0).contains(&x) || y < 157.0 {
            return Action::None;
        }
        let row = ((y - 157.0) / 56.0) as usize;
        if row >= count || (y - 157.0) % 56.0 >= 44.0 {
            return Action::None;
        }
        self.selected = row;
        if self.screen == Screen::Settings && row < 3 {
            if (240.0..=360.0).contains(&x) {
                let mut next = levels;
                next[row] = (((x - 250.0) / 10.0).round() * 10.0).clamp(0.0, 100.0) as u8;
                return Action::Levels(next);
            }
            return Action::None;
        }
        self.input(1024, levels)
    }
    pub fn input(&mut self, keys: i32, levels: [u8; 3]) -> Action {
        if keys & 16 != 0 {
            return Action::Quit;
        }
        if keys & 32 != 0 {
            match self.screen {
                Screen::Playing => self.go(Screen::Pause),
                Screen::Pause => self.go(Screen::Playing),
                Screen::Settings => self.go(self.origin),
                Screen::Complete => self.go(Screen::Title),
                Screen::Title => return Action::Quit,
            }
            return Action::None;
        }
        let count = match self.screen {
            Screen::Title => 3,
            Screen::Pause | Screen::Settings => 4,
            Screen::Complete => 2,
            Screen::Playing => return Action::None,
        };
        if keys & 64 != 0 {
            self.selected = (self.selected + count - 1) % count;
        }
        if keys & 128 != 0 {
            self.selected = (self.selected + 1) % count;
        }
        if self.screen == Screen::Settings && self.selected < 3 {
            let delta = if keys & 256 != 0 {
                -10
            } else if keys & 512 != 0 {
                10
            } else {
                0
            };
            if delta != 0 {
                let mut next = levels;
                next[self.selected] = (i16::from(next[self.selected]) + delta).clamp(0, 100) as u8;
                return Action::Levels(next);
            }
        }
        if keys & 1024 == 0 {
            return Action::None;
        }
        match (self.screen, self.selected) {
            (Screen::Title, 0) | (Screen::Pause, 1) | (Screen::Complete, 0) => {
                self.go(Screen::Playing);
                Action::Restart
            }
            (Screen::Title, 1) | (Screen::Pause, 2) => {
                self.origin = self.screen;
                self.go(Screen::Settings);
                Action::None
            }
            (Screen::Pause, 0) => {
                self.go(Screen::Playing);
                Action::None
            }
            (Screen::Pause, 3) | (Screen::Complete, 1) => {
                self.go(Screen::Title);
                Action::None
            }
            (Screen::Title, 2) => Action::Quit,
            (Screen::Settings, 3) => {
                self.go(self.origin);
                Action::None
            }
            _ => Action::None,
        }
    }
}
fn glyph(ch: u8) -> [u8; 7] {
    match ch {
        b'0' => [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
        b'1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        b'2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        b'3' => [0x1E, 0x01, 0x01, 0x0E, 0x01, 0x01, 0x1E],
        b'4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        b'5' => [0x1F, 0x10, 0x10, 0x1E, 0x01, 0x01, 0x1E],
        b'6' => [0x0E, 0x10, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        b'7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        b'8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        b'9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x01, 0x0E],
        b'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        b'C' => [0x0F, 0x10, 0x10, 0x10, 0x10, 0x10, 0x0F],
        b'D' => [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
        b'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        b'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        b'G' => [0x0F, 0x10, 0x10, 0x17, 0x11, 0x11, 0x0F],
        b'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        b'I' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x1F],
        b'J' => [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C],
        b'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        b'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        b'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        b'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        b'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        b'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        b'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        b'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        b'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        b'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        b'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        b'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        b'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        b'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        b'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        b'-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        b'/' => [0x01, 0x01, 0x02, 0x04, 0x08, 0x10, 0x10],
        b'%' => [0x19, 0x1A, 0x02, 0x04, 0x08, 0x0B, 0x13],
        b':' => [0x00, 0x04, 0x04, 0x00, 0x04, 0x04, 0x00],
        _ => [0; 7],
    }
}
pub fn text(x: f32, y: f32, scale: f32, s: &str, color: u32) {
    for (i, ch) in s.bytes().enumerate() {
        for (row, bits) in glyph(ch).into_iter().enumerate() {
            for col in 0..5 {
                if bits & (1 << (4 - col)) != 0 {
                    rect(
                        x + (i * 6 + col) as f32 * scale,
                        y + row as f32 * scale,
                        scale,
                        scale,
                        color,
                    );
                }
            }
        }
    }
}
pub fn draw(menu: &Menu, levels: [u8; 3]) {
    if menu.screen == Screen::Playing {
        text(
            18.0,
            18.0,
            1.5,
            "A/D MOVE  SPACE JUMP  R RESET  ESC PAUSE",
            0xc4d5dfb0,
        );
        return;
    }
    rect(0.0, 0.0, 960.0, 540.0, 0x080f1890);
    rect(44.0, 42.0, 422.0, 453.0, 0x080f18de);
    rect(44.0, 42.0, 3.0, 453.0, 0x78d6e5ff);
    let heading = match menu.screen {
        Screen::Title => "PLATFORMER LAB",
        Screen::Pause => "PAUSED",
        Screen::Settings => "AUDIO SETTINGS",
        Screen::Complete => "EXIT REACHED",
        Screen::Playing => unreachable!(),
    };
    text(68.0, 78.0, 3.0, heading, 0xd8e6edff);
    text(68.0, 115.0, 1.5, "NON-CANONICAL PROTOTYPE", 0x8ba5b8ff);
    let labels: &[&str] = match menu.screen {
        Screen::Title => &["PLAY", "SETTINGS", "QUIT"],
        Screen::Pause => &["RESUME", "RESTART", "SETTINGS", "TITLE"],
        Screen::Settings => &["MUSIC", "AMBIENCE", "EFFECTS", "BACK"],
        Screen::Complete => &["REPLAY", "TITLE"],
        Screen::Playing => unreachable!(),
    };
    for (i, label) in labels.iter().enumerate() {
        let y = 165.0 + i as f32 * 56.0;
        let focused = i == menu.selected;
        if focused {
            rect(62.0, y - 8.0, 386.0, 44.0, 0x22394bff);
            rect(62.0, y - 8.0, 3.0, 44.0, 0x78d6e5ff);
        }
        text(
            80.0,
            y + 4.0,
            2.5,
            label,
            if focused { 0xe2f2f8ff } else { 0xa6bbc9ff },
        );
        if menu.screen == Screen::Settings && i < 3 {
            rect(250.0, y + 8.0, 100.0, 7.0, 0x37546bff);
            rect(250.0, y + 8.0, f32::from(levels[i]), 7.0, 0x78d6e5ff);
            text(367.0, y + 4.0, 2.0, &format!("{}%", levels[i]), 0xd8e6edff);
        }
    }
    text(
        68.0,
        430.0,
        1.5,
        "CLICK OR UP/DOWN  ENTER CONFIRM",
        0xa6bbc9ff,
    );
    text(
        68.0,
        453.0,
        1.5,
        if menu.screen == Screen::Settings {
            "CLICK BAR / LEFT RIGHT  ESC BACK"
        } else {
            "CONTROLLER: DPAD / A / B"
        },
        0xa6bbc9ff,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn menu_route_and_audio_scene() {
        let mut m = Menu::new();
        let levels = [60, 25, 70];
        assert!(m.title_music());
        m.input(128 | 1024, levels);
        assert_eq!(m.screen, Screen::Settings);
        assert_eq!(m.input(512, levels), Action::Levels([70, 25, 70]));
        m.input(32, levels);
        assert_eq!(m.input(1024, levels), Action::Restart);
        assert!(!m.title_music());
        m.input(32, levels);
        assert_eq!(m.screen, Screen::Pause);
        m.input(1024, levels);
        assert_eq!(m.screen, Screen::Playing);
    }
}
