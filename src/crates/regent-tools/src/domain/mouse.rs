//! How the mouse is used at one place: which button, how often, what is held.

/// Windows' codes for the keys that can be held during a click.
pub const CTRL: u8 = 0x11;
pub const SHIFT: u8 = 0x10;
pub const ALT: u8 = 0x12;
pub const WIN: u8 = 0x5B;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Button {
    #[default]
    Left,
    Right,
    Middle,
    /// The two at the side of a mouse: in a browser, one page back or forward.
    Back,
    Forward,
}

/// What is done where the mouse goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClickKind {
    pub button: Button,
    /// 0 only moves there, and stays.
    pub times: u8,
    /// Keys held meanwhile; 0 for none.
    pub held: [u8; 4],
    /// How long the button stays down.
    pub hold_ms: u32,
}

impl Default for ClickKind {
    fn default() -> Self {
        Self::LEFT
    }
}

impl ClickKind {
    pub const LEFT: Self = Self::with(Button::Left, 1);
    pub const DOUBLE: Self = Self::with(Button::Left, 2);
    pub const RIGHT: Self = Self::with(Button::Right, 1);
    pub const HOVER: Self = Self::with(Button::Left, 0);

    const fn with(button: Button, times: u8) -> Self {
        Self {
            button,
            times,
            held: [0; 4],
            hold_ms: 0,
        }
    }

    /// The keys that are held, in order.
    pub fn keys(&self) -> impl DoubleEndedIterator<Item = u8> + use<> {
        self.held.into_iter().filter(|vk| *vk != 0)
    }

    /// This, with the button and the held keys that `words` name:
    /// "ctrl+shift", "middle", "alt+right".
    pub fn using(mut self, words: &str) -> Result<Self, String> {
        let words = words.to_lowercase();
        let mut held = Vec::new();
        for word in words.split('+').map(str::trim).filter(|w| !w.is_empty()) {
            let button = match word {
                "left" => Button::Left,
                "right" => Button::Right,
                "middle" | "wheel" => Button::Middle,
                "back" | "x1" => Button::Back,
                "forward" | "x2" => Button::Forward,
                key => {
                    let vk = modifier(key).ok_or_else(|| {
                        format!(
                            "'{key}' is no mouse button (left, right, middle, back, forward) and \
                             no key to hold during a click (ctrl, shift, alt, win)"
                        )
                    })?;
                    if !held.contains(&vk) {
                        held.push(vk);
                    }
                    continue;
                }
            };
            self.button = button;
        }
        for (place, vk) in self.held.iter_mut().zip(held) {
            *place = vk;
        }
        Ok(self)
    }

    #[must_use]
    pub fn label(&self) -> String {
        let press = match (self.times, self.button) {
            (0, _) => return "move the mouse to".into(),
            (1, Button::Left) => "click",
            (1, Button::Right) => "right-click",
            (1, Button::Middle) => "middle-click",
            (1, Button::Back) => "press the mouse's back button",
            (1, Button::Forward) => "press the mouse's forward button",
            (2, Button::Left) => "double-click",
            (3, Button::Left) => "triple-click",
            _ => "click several times",
        };
        let mut said: String = self.keys().map(|vk| format!("{}+", key_name(vk))).collect();
        said.push_str(press);
        if self.hold_ms > 0 {
            said.push_str(&format!(" and hold for {} ms", self.hold_ms));
        }
        said
    }
}

/// A key that changes what others do, by the names people and models use.
#[must_use]
pub fn modifier(name: &str) -> Option<u8> {
    Some(match name {
        "win" | "windows" | "super" | "meta" | "cmd" | "command" => WIN,
        "ctrl" | "control" => CTRL,
        "alt" | "option" => ALT,
        "shift" => SHIFT,
        _ => return None,
    })
}

fn key_name(vk: u8) -> &'static str {
    match vk {
        CTRL => "ctrl",
        SHIFT => "shift",
        ALT => "alt",
        _ => "win",
    }
}

#[cfg(test)]
#[path = "tests/mouse.rs"]
mod tests;
