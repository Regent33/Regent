//! Time resolution for the `reminder` tool: one-off fire times and local
//! formatting. Errors are plain `String`s — `reminder.rs` wraps them into its
//! tool error. Recurrences need nothing: regent-cron counts local time too.

use chrono::{DateTime, Duration, Local, NaiveDateTime, NaiveTime, TimeZone};

/// Resolve a one-off fire time to an epoch. ISO/RFC3339 and `YYYY-MM-DD HH:MM`
/// are honoured; bare `HH:MM` means today, or tomorrow if already past.
// ponytail: no full natural-language date parsing — the model normalizes
// "tomorrow at 3pm" into an ISO datetime before calling. This only covers
// the two shapes a human types directly.
pub(super) fn resolve_at(raw: &str) -> Result<f64, String> {
    let raw = raw.trim();
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Ok(dt.timestamp() as f64);
    }
    for fmt in [
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M",
    ] {
        if let Ok(nd) = NaiveDateTime::parse_from_str(raw, fmt) {
            return local_epoch(nd);
        }
    }
    if let Ok(time) = NaiveTime::parse_from_str(raw, "%H:%M") {
        let now = Local::now();
        let mut nd = now.date_naive().and_time(time);
        if local_epoch(nd).is_ok_and(|e| e <= now.timestamp() as f64) {
            nd = (now.date_naive() + Duration::days(1)).and_time(time);
        }
        return local_epoch(nd);
    }
    Err(format!(
        "could not parse time '{raw}' — use \"HH:MM\" or an ISO datetime like 2026-07-20T09:00"
    ))
}

/// A local wall time to an epoch, honest about daylight saving: the
/// spring-forward gap is an error (that time never happens), the fall-back
/// fold takes the FIRST occurrence (the reminder fires sooner, not later).
fn local_epoch(nd: NaiveDateTime) -> Result<f64, String> {
    match Local.from_local_datetime(&nd) {
        chrono::LocalResult::Single(dt) => Ok(dt.timestamp() as f64),
        chrono::LocalResult::Ambiguous(first, _second) => Ok(first.timestamp() as f64),
        chrono::LocalResult::None => Err(format!(
            "{nd} does not exist in your timezone (skipped by daylight saving) — pick another time"
        )),
    }
}

pub(super) fn fmt_local(epoch: f64) -> String {
    Local
        .timestamp_opt(epoch as i64, 0)
        .single()
        .map(|dt| dt.format("%A, %B %e, %Y at %I:%M %p (UTC%:z)").to_string())
        .unwrap_or_else(|| format!("epoch {epoch}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_at_still_handles_the_three_shapes() {
        assert!(resolve_at("2999-01-01T09:00:00").unwrap() > 0.0);
        assert!(resolve_at("12:34").is_ok());
        assert!(
            resolve_at("someday")
                .unwrap_err()
                .contains("could not parse")
        );
    }
}
