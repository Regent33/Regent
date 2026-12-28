//! When a job runs: the shapes there are, how each is written, and its next time.

use crate::domain::cron_line::CronLine;
use crate::domain::errors::CronError;
use chrono::TimeZone;
use serde::{Deserialize, Serialize};

/// Seconds since the epoch, as the scheduler counts them.
fn now_epoch() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or_default()
}

/// `"09:30"`, `"9:30"`, `"9:30 pm"`, `"9pm"` → (hour, minute), 24h. Accepting
/// the am/pm forms is the difference between a model writing a schedule the
/// user asked for and one it had to convert in its head.
fn parse_hhmm(text: &str, raw: &str) -> Result<(u8, u8), CronError> {
    let bad = || CronError::InvalidSchedule(raw.to_owned());
    let lower = text.trim().to_ascii_lowercase();
    let (clock, meridiem) = if let Some(rest) = lower.strip_suffix("pm") {
        (rest.trim_end(), Some(12))
    } else if let Some(rest) = lower.strip_suffix("am") {
        (rest.trim_end(), Some(0))
    } else {
        (lower.as_str(), None)
    };
    let (h, m) = clock.split_once(':').unwrap_or((clock, "0"));
    let (mut hour, minute): (u8, u8) = (
        h.trim().parse().map_err(|_| bad())?,
        m.trim().parse().map_err(|_| bad())?,
    );
    if let Some(shift) = meridiem {
        // 12am = 00:00 and 12pm = 12:00 — the one hour where +12 is wrong.
        // Only with an explicit meridiem: bare "12:30" is 24h noon.
        if hour == 12 {
            hour = 0;
        }
        hour += shift;
    }
    if hour > 23 || minute > 59 {
        return Err(bad());
    }
    Ok((hour, minute))
}

/// `"2026-12-30 09:00"`, with a space or a `T`: that moment, local time.
fn on_a_date(text: &str) -> Option<f64> {
    let text = text.trim().replacen('T', " ", 1);
    let shapes = ["%Y-%m-%d %H:%M", "%Y-%m-%d %H:%M:%S"];
    let at = shapes
        .iter()
        .find_map(|shape| chrono::NaiveDateTime::parse_from_str(&text, shape).ok())?;
    let at = chrono::Local.from_local_datetime(&at).earliest()?;
    Some(at.timestamp() as f64)
}

/// Supported schedule shapes. `Display` writes each as [`Schedule::parse`]
/// reads it, so a schedule can be shown, changed and given back.
///
/// Wall-clock shapes (`daily`, `once`, a cron line) are **local time**, not UTC: a user
/// who says "8pm" means 8pm where they are, and a UTC reading fired those
/// jobs `offset` hours off with no error to notice.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Schedule {
    /// `"30m"`, `"2h"`, `"1d"` — fixed period.
    Every { seconds: u64 },
    /// `"daily 09:30"` — once per day at local wall time.
    Daily { hour: u8, minute: u8 },
    /// Fires once at the given epoch, then the job disables itself.
    OneShot { at_epoch: f64 },
    /// `"30 7 * * 1-5"` — a five-part cron line, local wall time.
    Cron { line: String },
}

impl std::fmt::Display for Schedule {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Every { seconds } => {
                let units = [(86_400, 'd'), (3_600, 'h'), (60, 'm')];
                let whole = units.iter().find(|(size, _)| seconds % size == 0);
                let (size, unit) = whole.unwrap_or(&(1, 's'));
                write!(f, "{}{unit}", seconds / size)
            }
            Self::Daily { hour, minute } => write!(f, "daily {hour:02}:{minute:02}"),
            Self::OneShot { at_epoch } => write!(f, "@{at_epoch}"),
            Self::Cron { line } => f.write_str(line),
        }
    }
}

impl Schedule {
    pub fn parse(raw: &str) -> Result<Self, CronError> {
        let trimmed = raw.trim();
        if let Some(rest) = trimmed.strip_prefix("daily ") {
            let (hour, minute) = parse_hhmm(rest, raw)?;
            return Ok(Self::Daily { hour, minute });
        }
        // `once HH:MM` — the next local occurrence, then the job retires. This
        // is the "do this at 8pm" case; making the caller compute a Unix epoch
        // for it was the whole reason one-shots were unusable.
        if let Some(rest) = trimmed.strip_prefix("once ") {
            if let Some(at_epoch) = on_a_date(rest) {
                return Ok(Self::OneShot { at_epoch });
            }
            let (hour, minute) = parse_hhmm(rest, raw)?;
            let at_epoch = Self::Daily { hour, minute }
                .next_after(now_epoch())
                .ok_or_else(|| CronError::InvalidSchedule(raw.to_owned()))?;
            return Ok(Self::OneShot { at_epoch });
        }
        if let Some(epoch) = trimmed.strip_prefix('@') {
            let at_epoch = epoch
                .parse()
                .map_err(|_| CronError::InvalidSchedule(raw.to_owned()))?;
            return Ok(Self::OneShot { at_epoch });
        }
        let fields: Vec<&str> = trimmed.split_whitespace().collect();
        if fields.len() == 5 {
            // One that never comes (31 February) is as wrong as one nobody can read.
            return CronLine::parse(trimmed)
                .filter(|line| line.next_after(now_epoch()).is_some())
                .map(|_| Self::Cron {
                    line: fields.join(" "),
                })
                .ok_or_else(|| CronError::InvalidSchedule(raw.to_owned()));
        }
        // `in 2h`: that much later, once. Without a word for it, "in two hours"
        // was scheduled as "every two hours".
        let later = trimmed.strip_prefix("in ").map(str::trim);
        let period = later.unwrap_or(trimmed);
        let seconds = period
            .char_indices()
            .next_back()
            .and_then(|(at, unit)| {
                let size = match unit {
                    's' => 1,
                    'm' => 60,
                    'h' => 3_600,
                    'd' => 86_400,
                    _ => return None,
                };
                period[..at].parse::<u64>().ok()?.checked_mul(size)
            })
            .ok_or_else(|| CronError::InvalidSchedule(raw.to_owned()))?;
        if seconds == 0 {
            return Err(CronError::InvalidSchedule(raw.to_owned()));
        }
        if later.is_some() {
            let at_epoch = now_epoch() + seconds as f64;
            return Ok(Self::OneShot { at_epoch });
        }
        Ok(Self::Every { seconds })
    }

    /// The next fire time strictly after `now`. None = exhausted one-shot.
    #[must_use]
    pub fn next_after(&self, now: f64) -> Option<f64> {
        match self {
            Self::Every { seconds } => Some(now + *seconds as f64),
            Self::Daily { hour, minute } => {
                // Local wall time: walk today then tomorrow, taking the first
                // instant strictly after `now`. `.earliest()` is None inside a
                // DST spring-forward gap — that day simply has no such clock
                // time, so fall through to the next one.
                let today = chrono::Local
                    .timestamp_opt(now as i64, 0)
                    .single()?
                    .date_naive();
                (0..=1).find_map(|days| {
                    let at = (today + chrono::Duration::days(days))
                        .and_hms_opt(u32::from(*hour), u32::from(*minute), 0)?
                        .and_local_timezone(chrono::Local)
                        .earliest()?
                        .timestamp() as f64;
                    (at > now).then_some(at)
                })
            }
            Self::OneShot { at_epoch } => (*at_epoch > now).then_some(*at_epoch),
            Self::Cron { line } => CronLine::parse(line)?.next_after(now),
        }
    }

    /// Period used for the catch-up clamp; None for one-shots.
    #[must_use]
    pub fn period_seconds(&self) -> Option<u64> {
        match self {
            Self::Every { seconds } => Some(*seconds),
            Self::Daily { .. } => Some(86_400),
            Self::OneShot { .. } => None,
            // As far apart as its next two.
            Self::Cron { .. } => {
                let next = self.next_after(now_epoch())?;
                Some((self.next_after(next)? - next) as u64)
            }
        }
    }
}

#[cfg(test)]
#[path = "tests/entities.rs"]
mod tests;
