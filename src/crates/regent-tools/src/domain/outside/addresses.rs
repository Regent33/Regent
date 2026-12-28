//! Addresses that would take something out, or send it to somebody the owner
//! never named. Split from `outside.rs` (file-size rule).

use super::Outside;

impl Outside {
    /// How many letters of `address` came from neither the owner nor anything
    /// read. A page's own links carry none; an address made up to take the
    /// conversation's words along carries all of them.
    #[must_use]
    pub fn unseen(&self, address: &str) -> usize {
        let known = self.known();
        let lower = address.to_lowercase();
        lower
            .split(['/', '?', '&', '=', '#', ';'])
            .zip(address.split(['/', '?', '&', '=', '#', ';']))
            .filter(|(lower, piece)| !known.read.contains(piece) && !known.said.contains(lower))
            .map(|(_, piece)| piece.chars().count())
            .sum()
    }

    /// Adds what an address carried to the running count and returns it.
    pub fn carry(&self, letters: usize) -> usize {
        let mut known = self.known();
        known.carried += letters;
        known.carried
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

    pub(crate) fn may_spend(&self, service: &'static str, things: usize) {
        let mut known = self.known();
        known.spending.retain(|(name, _)| *name != service);
        known.spending.push((service, things));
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
