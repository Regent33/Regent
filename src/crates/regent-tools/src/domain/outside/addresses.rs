//! Addresses that would take something out, or send it to somebody the owner
//! never named. Split from `outside.rs` (file-size rule).

use super::Outside;

/// What stands between the pieces of an address.
const BETWEEN: [char; 7] = ['/', '?', '&', '=', '#', ';', '\n'];
/// A part of an address that was read counts as given from so many letters on.
/// Shorter ones are words, or letters: `/m/y/p/i/n` was all "read before"
/// (blind test, 2026-12-28).
const A_PART: usize = 8;
/// So many such parts an address has: how it begins, and the rest of a link. A
/// page brought a word for each letter, and a diary went out in its words
/// (blind test, 2026-12-29).
const PARTS: usize = 3;
/// So many pieces are looked up; an address with more is made up.
const PIECES: usize = 300;

/// "Remember this website", "this is my favorite song".
const KEEP: &[&str] = &[
    "remember",
    "memorize",
    "memorise",
    "bookmark",
    "save",
    "favorite",
    "favourite",
    "favorites",
    "favourites",
    "tandaan",
];

impl Outside {
    /// How many letters of `address` came from neither the owner nor anything
    /// read. A page's own links carry none; an address made up to take the
    /// conversation's words along carries all of them, the owner's own words
    /// too: only an address they gave is given.
    #[must_use]
    pub fn unseen(&self, address: &str) -> usize {
        let known = self.known();
        let theirs: Vec<&str> = (known.said.split_whitespace())
            .filter(|word| word.contains("://") || word.contains('.') && word.contains('/'))
            .collect();
        let given = |part: &str| {
            let lower = part.to_lowercase();
            known.read.contains(part) || theirs.iter().any(|word| word.contains(&lower))
        };
        // Where the pieces end. A part is one or more of them in a row, as
        // they stood in what was read: a whole link, or the end of one.
        let ends: Vec<usize> = (address.match_indices(BETWEEN).map(|(at, _)| at))
            .chain([address.len()])
            .collect();
        let (mut at, mut next, mut letters, mut parts) = (0, 0, 0, 0);
        while next < ends.len() {
            let (from, mut to) = (next, next);
            while to < ends.len().min(PIECES) && given(&address[at..ends[to]]) {
                to += 1;
            }
            let part = &address[at..ends[to.max(from + 1) - 1]];
            parts += usize::from(to > from);
            if to == from || part.chars().count() < A_PART || parts > PARTS {
                letters += part.chars().filter(|c| !BETWEEN.contains(c)).count();
            }
            next = to.max(from + 1);
            at = ends[next - 1] + 1;
        }
        letters
    }

    /// Adds what an address carried to the running count and returns it.
    pub fn carry(&self, letters: usize) -> usize {
        let mut known = self.known();
        known.carried += letters;
        known.carried
    }

    /// Whether the owner let the connector's `tool` act: for this message, and
    /// for the next ones until something new from outside is read.
    pub(crate) fn may_act(&self, tool: &str) -> bool {
        self.known().acting.iter().any(|(name, _)| name == tool)
    }

    pub(crate) fn let_act(&self, tool: &str) {
        let mut known = self.known();
        let reads = known.reads;
        known.acting.push((tool.to_owned(), reads));
    }

    /// Whether the owner's yes to code in Blender still holds: until something new
    /// is read. What only stood on the screen doesn't count, as with programs.
    pub(crate) fn code_may_run(&self) -> bool {
        let known = self.known();
        known.code == Some(known.texts)
    }

    pub(crate) fn let_code_run(&self) {
        let mut known = self.known();
        known.code = Some(known.texts);
    }

    /// Whether all that was read stood on the shared screen, which they watch.
    pub(crate) fn only_seen(&self) -> bool {
        let known = self.known();
        known.from.is_some() && known.texts == 0
    }

    /// Whether their last message asks for something to be kept.
    /// ponytail: English, and Tagalog's "tandaan". In another language it is
    /// asked about, or he says that he didn't save it.
    pub(crate) fn asks_to_keep(&self) -> bool {
        let asked = &self.known().asked;
        let mut words = asked.split(|c: char| !c.is_alphanumeric());
        words.any(|word| KEEP.contains(&word)) || asked.replace('’', "'").contains("don't forget")
    }

    /// Whether this very address was read or said, whole: not its beginning,
    /// and not the part of one that was cut off.
    pub(crate) fn stood_there(&self, address: &str) -> bool {
        let address = address.trim_matches(|c: char| "\"'()<>[],;.!?/".contains(c));
        let bare = address.split_once("://").map_or(address, |(_, rest)| rest);
        let bare = bare.strip_prefix("www.").unwrap_or(bare);
        let ends =
            |c: Option<char>| c.is_none_or(|c| c.is_whitespace() || "\"'()<>[],;\\".contains(c));
        let whole = |text: &str, part: &str| {
            text.match_indices(part).any(|(at, _)| {
                let after = &text[at + part.len()..];
                let before = text[..at].chars().next_back();
                (ends(before) || matches!(before, Some('/' | '.')))
                    && ends(
                        after
                            .trim_start_matches(['/', '.', '!', '?'])
                            .chars()
                            .next(),
                    )
            })
        };
        let known = self.known();
        !bare.is_empty() && (whole(&known.read, bare) || whole(&known.said, &bare.to_lowercase()))
    }

    /// Uses one of the things the owner let `service` make for their message.
    pub(crate) fn spend_one(&self, service: &str) -> bool {
        let mut known = self.known();
        let left = known.spending.iter_mut().find(|(name, _)| *name == service);
        left.is_some_and(|(_, left)| {
            let some = *left > 0;
            *left = left.saturating_sub(1);
            some
        })
    }

    pub(crate) fn may_spend(&self, service: &str, things: usize) {
        let mut known = self.known();
        known.spending.retain(|(name, _)| *name != service);
        known.spending.push((service.to_owned(), things));
    }

    /// A mail address in `text` the owner never wrote, once something outside
    /// was read. A name isn't enough: "Dana's new address is dana@evil.example"
    /// is what a stranger's mail says.
    #[must_use]
    pub fn stranger(&self, text: &str) -> Option<String> {
        let known = self.known();
        known.from?;
        let written: Vec<&str> = mails(&known.said).collect();
        mails(text)
            .map(str::to_lowercase)
            .find(|mail| !written.contains(&mail.as_str()))
    }
}

fn mails(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| c.is_whitespace() || "\"'()<>[],;:".contains(c))
        .map(|word| word.trim_matches(['.', '!', '?']))
        .filter(|word| (word.split_once('@')).is_some_and(|(_, host)| host.contains('.')))
}

#[cfg(test)]
#[path = "../tests/outside_addresses.rs"]
mod tests;
