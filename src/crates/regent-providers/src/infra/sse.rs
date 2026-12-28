//! Server-sent events: what has come in so far of an answer that is still
//! being written.

use serde_json::Value;

/// Holds bytes until their line is whole. A chunk may end in the middle of a
/// letter (é, 你), which read on its own turns into "�".
#[derive(Default)]
pub(crate) struct Events(Vec<u8>);

impl Events {
    /// The events that are complete with `chunk`. Only `data:` lines carry
    /// one; the closing `[DONE]` is not JSON.
    pub(crate) fn push(&mut self, chunk: &[u8]) -> Vec<Value> {
        self.0.extend_from_slice(chunk);
        let Some(end) = self.0.iter().rposition(|byte| *byte == b'\n') else {
            return Vec::new();
        };
        let whole: Vec<u8> = self.0.drain(..=end).collect();
        String::from_utf8_lossy(&whole)
            .lines()
            .filter_map(|line| serde_json::from_str(line.strip_prefix("data:")?.trim()).ok())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_event_cut_anywhere_is_read_whole() {
        let sent =
            "event: x\r\ndata: {\"t\":\"né 你好 🙂\"}\r\n\r\ndata:{\"t\":2}\n\ndata: [DONE]\n";
        let whole = vec![json!({"t": "né 你好 🙂"}), json!({"t": 2})];
        for at in 0..sent.len() {
            let mut events = Events::default();
            let mut heard = events.push(&sent.as_bytes()[..at]);
            heard.extend(events.push(&sent.as_bytes()[at..]));
            assert_eq!(heard, whole, "cut at {at}");
        }
    }
}
