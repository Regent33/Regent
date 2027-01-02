//! A folder of numbered PNGs, as Blender renders an animation, read as one
//! film. A gap is an error with its numbers: ffmpeg would stop at it and call
//! the short film finished.

use super::edit_cmd::Target;
use super::error::MediaError;
use super::export::LOCAL_ONLY;
use super::export_video::video_options;
use std::path::Path;

/// More gaps than this say no more.
const GAPS: usize = 5;

#[derive(Debug, PartialEq, Eq)]
pub struct PictureRow {
    /// The files' names as ffmpeg counts through them: `shot_%04d.png`.
    pattern: String,
    /// The first file, to learn the size from.
    pub first_name: String,
    first: u64,
    pub count: u64,
}

fn invalid(m: String) -> MediaError {
    MediaError::Invalid(m)
}

/// `shot_0012.png` as `shot_`, `0012`, `.png`; `None` without a number.
fn parts(name: &str) -> Option<(&str, &str, &str)> {
    let dot = name.len().checked_sub(4)?;
    let (stem, ext) = (name.get(..dot)?, name.get(dot..)?);
    let number = stem.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    let (head, number) = stem.split_at(number);
    (ext.eq_ignore_ascii_case(".png") && !number.is_empty()).then_some((head, number, ext))
}

fn gaps(numbers: &[u64]) -> Option<String> {
    let missing: Vec<String> = numbers
        .windows(2)
        .filter(|w| w[1] > w[0] + 1)
        .map(|w| match (w[0] + 1, w[1] - 1) {
            (a, b) if a == b => a.to_string(),
            (a, b) => format!("{a} to {b}"),
        })
        .collect();
    let more = match missing.len().saturating_sub(GAPS) {
        0 => String::new(),
        n => format!(" and {n} more gaps"),
    };
    (!missing.is_empty()).then(|| missing[..missing.len().min(GAPS)].join(", ") + &more)
}

/// The one row of pictures among the files `names` of a folder.
pub fn picture_row(names: &[String]) -> Result<PictureRow, MediaError> {
    let mut found: Vec<(u64, &str, &str, &str)> = names
        .iter()
        .filter_map(|n| parts(n))
        .filter_map(|(head, number, ext)| Some((number.parse().ok()?, head, number, ext)))
        .collect();
    found.sort_unstable();
    let Some(&(first, head, number, ext)) = found.first() else {
        return Err(invalid(
            "the folder holds no numbered PNG, like 0001.png".into(),
        ));
    };
    if let Some((_, other, ..)) = found.iter().find(|f| f.1 != head) {
        return Err(invalid(format!(
            "the folder holds two rows of pictures, '{head}' and '{other}': give each its own"
        )));
    }
    let width = found
        .iter()
        .map(|f| f.2.len())
        .min()
        .unwrap_or(number.len());
    if let Some(odd) = found
        .iter()
        .find(|f| f.2.len() > width && f.2.starts_with('0'))
    {
        return Err(invalid(format!(
            "'{head}{number}' and '{head}{}' are numbered in two ways; give all as many digits",
            odd.2
        )));
    }
    let numbers: Vec<u64> = found.iter().map(|f| f.0).collect();
    if let Some(missing) = gaps(&numbers) {
        return Err(invalid(format!(
            "pictures are missing: {missing}. Render them first"
        )));
    }
    Ok(PictureRow {
        pattern: format!("{}%0{width}d{ext}", head.replace('%', "%%")),
        first_name: format!("{head}{number}{ext}"),
        first,
        count: numbers.len() as u64,
    })
}

/// The ffmpeg command that makes the film `out` from the row in `dir`.
pub fn row_args(
    row: &PictureRow,
    dir: &Path,
    (w, h): (u32, u32),
    fps: u32,
    out: &Path,
    t: &Target,
) -> Result<Vec<String>, MediaError> {
    if !(1..=60).contains(&fps) {
        return Err(invalid(format!("fps {fps} must be between 1 and 60")));
    }
    let opts = video_options(&t.fmt, (w, h, fps), t.encoders)?;
    let mut a: Vec<String> = ["-hide_banner", "-loglevel", "error", "-n", "-f", "image2"]
        .map(String::from)
        .into();
    a.extend(["-framerate".into(), fps.to_string()]);
    a.extend(["-start_number".into(), row.first.to_string()]);
    a.extend(LOCAL_ONLY.map(String::from));
    let dir = dir.to_string_lossy().replace('%', "%%");
    a.extend([
        "-i".into(),
        Path::new(&dir)
            .join(&row.pattern)
            .to_string_lossy()
            .into_owned(),
    ]);
    let mut vf: Vec<&str> = Vec::new();
    if w % 2 + h % 2 > 0 {
        // A video has even sides: a picture with an odd one loses one pixel.
        vf.push("crop=trunc(iw/2)*2:trunc(ih/2)*2");
    }
    vf.extend(opts.tail_filter);
    if !vf.is_empty() {
        a.extend(["-vf".into(), vf.join(",")]);
    }
    a.push("-an".into());
    a.extend(opts.args);
    a.push(out.to_string_lossy().into_owned());
    Ok(a)
}

#[cfg(test)]
#[path = "tests/picture_row.rs"]
mod tests;
