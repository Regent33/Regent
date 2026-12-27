//! How loud and how bright: what is asked for, and what comes of it.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dial {
    Volume,
    Brightness,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    /// Only tell what it is.
    Read,
    /// Per cent.
    To(u8),
    By(i8),
    Mute(bool),
}

/// Per cent, and whether the sound is off.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Level {
    pub percent: u8,
    pub muted: bool,
}

/// One press of "louder".
pub const STEP: i64 = 10;

impl Dial {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Volume => "volume",
            Self::Brightness => "brightness",
        }
    }

    /// From what a model or a spoken sentence gives.
    pub fn change(self, way: Option<&str>, amount: Option<i64>) -> Result<Change, String> {
        let name = self.name();
        let percent = |n: i64| {
            u8::try_from(n)
                .ok()
                .filter(|n| *n <= 100)
                .ok_or_else(|| format!("{name} goes from 0 to 100 per cent, not {n}"))
        };
        let step = || percent(amount.unwrap_or(STEP)).map(|n| n as i8);
        match (way, self) {
            (Some("up"), _) => step().map(Change::By),
            (Some("down"), _) => step().map(|n| Change::By(-n)),
            (Some("mute"), Self::Volume) => Ok(Change::Mute(true)),
            (Some("unmute"), Self::Volume) => Ok(Change::Mute(false)),
            (Some(other), _) => Err(format!(
                "{name} can't go '{other}' (up, down{}), or give amount in per cent",
                if self == Self::Volume {
                    ", mute, unmute"
                } else {
                    ""
                }
            )),
            (None, _) => amount.map_or(Ok(Change::Read), |n| percent(n).map(Change::To)),
        }
    }
}

impl Change {
    /// What `was` becomes. Louder, or a level above 0, also ends a mute.
    #[must_use]
    pub fn of(self, was: Level) -> Level {
        let to = |percent: u8, muted| Level { percent, muted };
        match self {
            Self::Read => was,
            Self::To(percent) => to(percent, false),
            Self::By(by) => {
                let percent = (i16::from(was.percent) + i16::from(by)).clamp(0, 100) as u8;
                to(percent, was.muted && by < 0)
            }
            Self::Mute(muted) => to(was.percent, muted),
        }
    }

    #[must_use]
    pub fn label(self, dial: Dial) -> String {
        let name = dial.name();
        match self {
            Self::Read => format!("read the {name}"),
            Self::To(percent) => format!("set the {name} to {percent} %"),
            Self::By(by) if by < 0 => format!("turn the {name} down by {} %", -by),
            Self::By(by) => format!("turn the {name} up by {by} %"),
            Self::Mute(true) => "mute the sound".into(),
            Self::Mute(false) => "unmute the sound".into(),
        }
    }
}

/// What to tell them: the new level, and the old one when it was another.
#[must_use]
pub fn told(dial: Dial, was: Level, now: Level) -> String {
    let name = match dial {
        Dial::Volume => "Volume",
        Dial::Brightness => "Brightness",
    };
    let Level { percent, muted } = now;
    match (muted, was.muted) {
        (true, _) => format!("Muted. The volume stays at {percent} %."),
        (false, true) => format!("The sound is on again, at {percent} %."),
        _ if was.percent == percent => format!("{name} is at {percent} %."),
        _ => format!("{name} {percent} %, it was {} %.", was.percent),
    }
}

#[cfg(test)]
#[path = "tests/levels.rs"]
mod tests;
