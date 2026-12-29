//! `Range: bytes=...` for the `regent-create` scheme, so the preview seeks a
//! big clip and reads it in pieces. Pure: the scheme does the reading.

/// The most one answer carries: an open-ended ask gets this much and asks
/// again, so a 2 GB clip is never read into memory at once.
pub(crate) const MAX_PIECE: u64 = 8 << 20;

/// A range that starts past the end of the file (a 416).
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Unsatisfiable;

/// The first byte range `header` asks of a file of `len` bytes, as inclusive
/// `(start, end)`, at most [`MAX_PIECE`] long. `None`: no usable range, so the
/// whole file (HTTP lets a server ignore a header it can't read). Of several
/// ranges only the first is served.
pub(crate) fn range(header: &str, len: u64) -> Result<Option<(u64, u64)>, Unsatisfiable> {
    let Some((unit, spec)) = header.trim().split_once('=') else {
        return Ok(None);
    };
    if !unit.eq_ignore_ascii_case("bytes") {
        return Ok(None);
    };
    let first = spec.split(',').next().unwrap_or_default().trim();
    let Some((a, b)) = first.split_once('-') else {
        return Ok(None);
    };
    let number = |s: &str| {
        let s = s.trim();
        if s.bytes().all(|b| b.is_ascii_digit()) {
            s.parse::<u64>().ok()
        } else {
            None
        }
    };
    let (start, end) = match (a.trim().is_empty(), b.trim().is_empty()) {
        (true, true) => return Ok(None),
        // The last `n` bytes.
        (true, false) => match number(b) {
            None => return Ok(None),
            Some(0) => return Err(Unsatisfiable),
            Some(_) if len == 0 => return Err(Unsatisfiable),
            Some(n) => (len.saturating_sub(n.min(MAX_PIECE)), len - 1),
        },
        (false, open) => {
            let end = if open { Some(u64::MAX) } else { number(b) };
            let (Some(start), Some(end)) = (number(a), end) else {
                return Ok(None);
            };
            if end < start {
                return Ok(None);
            }
            if start >= len {
                return Err(Unsatisfiable);
            }
            (start, end.min(len - 1))
        }
    };
    Ok(Some((start, end.min(start.saturating_add(MAX_PIECE - 1)))))
}

#[cfg(test)]
#[path = "tests/create_range.rs"]
mod tests;
