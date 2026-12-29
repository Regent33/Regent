//! When a message was written, as the apps say it.

use serde_json::Value;

/// `at` in `body` in Unix seconds: the apps write seconds, milliseconds or a
/// date, as a number or as text.
pub(super) fn written(body: &[u8], at: &str) -> Option<u64> {
    let value: Value = serde_json::from_slice(body).ok()?;
    match value.pointer(at)? {
        Value::Number(n) => Some(seconds(n.as_u64()?)),
        Value::String(s) => match s.parse() {
            Ok(n) => Some(seconds(n)),
            Err(_) => {
                let date = chrono::DateTime::parse_from_rfc3339(s).ok()?;
                u64::try_from(date.timestamp()).ok()
            }
        },
        _ => None,
    }
}

/// In seconds this many are the year 5138; in milliseconds they are 1973.
fn seconds(n: u64) -> u64 {
    if n < 100_000_000_000 { n } else { n / 1000 }
}

#[cfg(test)]
mod tests {
    use super::written;

    #[test]
    fn every_way_the_apps_write_a_time() {
        let body = br#"{"ms": 1766900000123, "text": "1766900000", "none": null, "odd": "soon",
            "date": "2025-12-28T05:33:20.123Z", "deep": [{"t": 1766900000}]}"#;
        for at in ["/ms", "/text", "/date", "/deep/0/t"] {
            assert_eq!(written(body, at), Some(1_766_900_000), "{at}");
        }
        for at in ["/none", "/odd", "/missing"] {
            assert_eq!(written(body, at), None, "{at}");
        }
    }
}
