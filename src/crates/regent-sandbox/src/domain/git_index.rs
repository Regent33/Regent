//! Which folders a git index notes as repositories of their own (submodules):
//! `git status` goes into each of them. Read here, not asked of git, because
//! every command is followed by a look, and reading it takes a few ms even
//! with 100,000 files.

/// The names of the submodule entries in `index`, as git has them; `hash` is
/// the length of the repository's object names. `None`: not one git's
/// versions 2 to 4 describe, or an entry whose name lies in another file.
pub fn submodules(index: &[u8], hash: usize) -> Option<Vec<Vec<u8>>> {
    let word = |at: usize| Some(u32::from_be_bytes(index.get(at..at + 4)?.try_into().ok()?));
    let to_nul = |at: usize| index.get(at..)?.iter().position(|b| *b == 0);
    let version = word(4)?;
    if !index.starts_with(b"DIRC") || !(2..=4).contains(&version) {
        return None;
    }
    let (mut at, mut found) = (12, Vec::new());
    // Version 4 writes only how a name differs from the one before it.
    let mut last: Vec<u8> = Vec::new();
    for _ in 0..word(8)? {
        let is_submodule = word(at + 24)? & 0xF000 == 0xE000;
        let flags = at + 40 + hash;
        let bits = u16::from_be_bytes(index.get(flags..flags + 2)?.try_into().ok()?);
        let start = flags + if bits & 0x4000 == 0 { 2 } else { 4 };
        let name = if version == 4 {
            let (cut, rest) = varint(index, start)?;
            let end = rest + to_nul(rest)?;
            last.truncate(last.len().checked_sub(cut)?);
            last.extend_from_slice(&index[rest..end]);
            at = end + 1;
            &last[..]
        } else {
            let len = match usize::from(bits & 0xFFF) {
                0xFFF => to_nul(start)?,
                len => len,
            };
            at += (start - at + len + 8) & !7;
            index.get(start..start + len)?
        };
        if is_submodule {
            if name.is_empty() {
                return None;
            }
            found.push(name.to_vec());
        }
    }
    // What follows says more about the entries. A name in small letters must be
    // understood: with `link` they all lie in another file, and this one looks
    // empty. `sdir` only means that whole folders stand as one entry.
    while at + 8 + hash <= index.len() {
        let name = &index[at..at + 4];
        if name[0].is_ascii_lowercase() && name != b"sdir" {
            return None;
        }
        at += 8 + word(at + 4)? as usize;
    }
    Some(found)
}

/// Git's `decode_varint`: the number at `at`, and where it ends.
fn varint(from: &[u8], mut at: usize) -> Option<(usize, usize)> {
    let mut byte = *from.get(at)?;
    let mut value = usize::from(byte & 127);
    while byte & 128 != 0 {
        at += 1;
        byte = *from.get(at)?;
        value = value.checked_add(1)?.checked_mul(128)? + usize::from(byte & 127);
    }
    Some((value, at + 1))
}

#[cfg(test)]
#[path = "tests/git_index.rs"]
mod tests;
