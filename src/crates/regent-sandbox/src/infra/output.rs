//! What is kept of a command's output. All of it was, and `yes` filled the
//! computer's memory until its time was up (critics, 2027-01-02).

use std::collections::VecDeque;

/// Kept of the beginning, and as much of the end.
const EACH: usize = 8 << 20;

#[derive(Default)]
pub(super) struct Kept {
    first: Vec<u8>,
    last: VecDeque<u8>,
    left_out: usize,
}

impl Kept {
    pub fn add(&mut self, bytes: &[u8]) {
        let room = (EACH - self.first.len()).min(bytes.len());
        self.first.extend_from_slice(&bytes[..room]);
        self.last.extend(&bytes[room..]);
        let over = self.last.len().saturating_sub(EACH);
        self.last.drain(..over);
        self.left_out += over;
    }

    pub fn all(mut self) -> Vec<u8> {
        if self.left_out > 0 {
            let said = format!("\n[{} MB left out here]\n", self.left_out.div_ceil(1 << 20));
            self.first.extend(said.bytes());
        }
        self.first.extend(self.last);
        self.first
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn much_output_keeps_its_beginning_and_its_end() {
        let mut kept = Kept::default();
        kept.add(b"begin");
        for _ in 0..40 {
            kept.add(&vec![b'x'; 1 << 20]);
        }
        kept.add(b"end");
        let all = kept.all();
        assert!(all.starts_with(b"beginx") && all.ends_with(b"xend"));
        assert!(all.len() < 2 * EACH + 100);
        let text = String::from_utf8(all).unwrap();
        assert!(text.contains("\n[25 MB left out here]\n"));
    }

    #[test]
    fn less_than_that_is_kept_whole() {
        let mut kept = Kept::default();
        let mut whole = Vec::new();
        for n in 0..12u8 {
            kept.add(&vec![n; 1 << 20]);
            whole.extend(vec![n; 1 << 20]);
        }
        assert!(kept.all() == whole);
    }
}
