//! Reads chat files: a look at the head and the tail for the list, all of it
//! for the copy.

use crate::domain::draft::{Chat, Draft};
use crate::domain::tool::Tool;
use crate::infra::find::Found;
use crate::infra::lines::{Lines, Next};
use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};

const KB: usize = 1024;
/// A longer line is a picture or a file's text, never somebody's words.
const LONGEST_LINE: usize = 16 * KB * KB;
const LARGEST_FILE: u64 = 512 * (KB * KB) as u64;
const MOST_LETTERS: usize = 32 * KB * KB;

/// How far into a file its title and folder are looked for.
const HEAD: u64 = 1024 * KB as u64;
const HEAD_LINE: usize = 256 * KB;
/// A name given later is written at the end.
const TAIL: u64 = 64 * KB as u64;

/// Why a file that isn't empty, and has no line that makes sense, is left out.
pub(super) const DAMAGED: &str = "it isn't a chat Regent can read, or it is damaged";

/// Why a file can't be copied before it is opened.
pub(super) fn too_large(found: &Found) -> Option<String> {
    (found.bytes > LARGEST_FILE).then(|| "it is larger than 512 MB".to_owned())
}

/// Enough of the chat to list it.
pub(super) fn peek(tool: Tool, found: &Found) -> io::Result<Draft> {
    let mut file = File::open(&found.path)?;
    let mut draft = Draft::new(tool, found.changed_at);
    let mut lines = Lines::new(BufReader::with_capacity(64 * KB, &file), HEAD_LINE);
    let mut line = Vec::new();
    while lines.passed < HEAD && !(draft.has_words() && draft.cwd.is_some()) {
        match lines.next(&mut line)? {
            Next::Line => draft.line(&line),
            Next::TooLong => {}
            Next::End => return Ok(draft),
        }
    }
    let from = found.bytes.saturating_sub(TAIL).max(lines.passed);
    file.seek(SeekFrom::Start(from))?;
    let mut tail = Vec::new();
    file.take(TAIL).read_to_end(&mut tail)?;
    // The first one is half a line, or was read already.
    for line in tail.split(|b| *b == b'\n').skip(1) {
        draft.line(line);
    }
    Ok(draft)
}

/// The whole chat; `None` when nobody spoke in it. `Err` says why not, in
/// words for the person.
pub(super) fn whole(tool: Tool, found: &Found) -> Result<Option<Chat>, String> {
    if let Some(why) = too_large(found) {
        return Err(why);
    }
    let unreadable = |e: io::Error| format!("the file can't be read ({e})");
    let file = File::open(&found.path).map_err(unreadable)?;
    let mut lines = Lines::new(BufReader::with_capacity(256 * KB, file), LONGEST_LINE);
    let mut draft = Draft::new(tool, found.changed_at);
    let mut line = Vec::new();
    loop {
        match lines.next(&mut line).map_err(unreadable)? {
            Next::Line => draft.line(&line),
            Next::TooLong => {}
            Next::End => break,
        }
        if draft.helper {
            return Ok(None);
        }
        if draft.letters > MOST_LETTERS {
            return Err("there is too much text in it".to_owned());
        }
    }
    if draft.read == 0 && lines.passed > 0 {
        return Err(DAMAGED.to_owned());
    }
    Ok(draft.finish())
}
