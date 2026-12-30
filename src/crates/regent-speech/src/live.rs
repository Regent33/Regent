//! Fixed routes shared by the owner settings and the call server.
use crate::call_voices::{Gender, KEY_SLOTS, slot_var};
use Wire::*;

pub const SETTING: &str = "REGENT_LIVE_VOICE";
/// `female` or `male`: whose voice the owner wants to hear on a call.
pub const LIKE: &str = "REGENT_CALL_LIKE";
/// The model on the owner's own computer.
const LOCAL: &str = "local";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wire {
    Realtime,
    Live,
    Gemini,
    Qwen,
}

pub struct Model {
    pub id: &'static str,
    pub label: &'static str,
    pub wire: Wire,
}

const fn entry(id: &'static str, label: &'static str, wire: Wire) -> Model {
    Model { id, label, wire }
}

pub static MODELS: &[Model] = &[
    entry("gpt-live-1.2", "GPT-Live 1.2", Live),
    entry("gpt-live-1.1", "GPT-Live 1.1", Live),
    entry("gpt-realtime-2.1-mini", "GPT-Realtime 2.1 mini", Realtime),
    entry("gpt-realtime-2.1", "GPT-Realtime 2.1", Realtime),
    entry("gpt-realtime-1.5", "GPT-Realtime 1.5", Realtime),
    entry("gpt-realtime-2", "GPT-Realtime 2 (deprecated)", Realtime),
    entry("gemini-live-1", "Gemini Live 1", Gemini),
    entry("gemini-4-live", "Gemini 4 Live", Gemini),
    entry("qwen3.8-omni-flash-realtime", "Qwen 3.8 Omni Flash", Qwen),
    entry("qwen3.5-omni-plus-realtime", "Qwen 3.5 Omni Plus", Qwen),
    entry("qwen3.5-omni-flash-realtime", "Qwen 3.5 Omni Flash", Qwen),
    entry(
        "qwen3-omni-flash-realtime-2025-09-15",
        "Qwen 3 Omni Flash (legacy)",
        Qwen,
    ),
    entry(LOCAL, "LocalAI (free, on this computer)", Realtime),
];

impl Model {
    /// Free, without a key, and what is said never leaves this computer.
    pub fn is_local(&self) -> bool {
        self.id == LOCAL
    }
    pub fn provider(&self) -> &'static str {
        match self.wire {
            _ if self.is_local() => "This computer",
            Gemini => "Google",
            Live | Realtime => "OpenAI",
            Qwen => "Alibaba Cloud (Singapore)",
        }
    }
    /// Empty for the one on this computer.
    pub fn key(&self) -> &'static str {
        match self.wire {
            _ if self.is_local() => "",
            Gemini => "GEMINI_API_KEY",
            Live | Realtime => "OPENAI_API_KEY",
            Qwen => "DASHSCOPE_API_KEY",
        }
    }
    /// The voice it is asked to speak with: like the character picked (`LIKE`),
    /// a man's until then, as Regent's own. Names checked on 2026-12-24 and 26:
    /// OpenAI's Realtime and Live guides, Alibaba's voice list, Google's Chirp
    /// voices. Google doesn't say which names its live models take, so a
    /// refused name is left out (`live/socket.rs`). The one on this computer
    /// names its own.
    pub fn voice(&self, like: Option<&str>) -> Option<&'static str> {
        let [her, his] = match self.wire {
            _ if self.is_local() => return None,
            Live => ["marin", "meridian"],
            Realtime => ["marin", "cedar"],
            Gemini => ["Kore", "Puck"],
            Qwen if self.is_legacy_qwen() => ["Cherry", "Ethan"],
            Qwen => ["Jennifer", "Aiden"],
        };
        Some(if like == Some("female") { her } else { his })
    }
    pub fn gender(&self, like: Option<&str>) -> Option<Gender> {
        self.voice(like)?;
        Some(if like == Some("female") {
            Gender::Female
        } else {
            Gender::Male
        })
    }
    /// Alibaba documents neither tools nor pictures for it.
    pub fn is_legacy_qwen(&self) -> bool {
        self.id == "qwen3-omni-flash-realtime-2025-09-15"
    }
    pub fn workspace(&self) -> bool {
        self.id == "qwen3.8-omni-flash-realtime"
    }
}

#[derive(Clone)]
pub struct Choice {
    pub model: &'static Model,
    pub slot: u8,
    /// Which one of the provider's: Alibaba's workspace, or for the model on
    /// this computer its server's address.
    pub workspace: String,
}

impl Choice {
    pub fn key_name(&self) -> String {
        slot_var(self.model.key(), self.slot)
    }
}

pub fn select(id: &str, slot: u8, workspace: &str) -> Result<String, String> {
    let model = MODELS
        .iter()
        .find(|m| m.id == id)
        .ok_or("Choose a listed live voice model.")?;
    if !(1..=KEY_SLOTS).contains(&slot) {
        return Err("Invalid live voice key slot.".into());
    }
    if model.is_local() {
        if !on_this_computer(workspace) {
            return Err("Enter the server's address on this computer, such as \
                 ws://127.0.0.1:8080/v1/realtime?model=my-voice."
                .into());
        }
    } else if model.workspace() {
        if !(1..=63).contains(&workspace.len())
            || workspace.starts_with('-')
            || workspace.ends_with('-')
            || !workspace
                .bytes()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
        {
            return Err("Enter the Singapore workspace ID, without a URL.".into());
        }
    } else if !workspace.is_empty() {
        return Err("This model does not use a workspace ID.".into());
    }
    Ok(format!("{id}|{slot}|{workspace}"))
}

/// The microphone goes there, unencrypted and without asking again, so it is
/// this computer or nothing.
// ponytail: another computer at home would need wss and a yes of its own.
fn on_this_computer(address: &str) -> bool {
    let rest = address.strip_prefix("ws://").unwrap_or_default();
    let host = rest.split(['/', '?']).next().unwrap_or_default();
    let (name, port) = host.rsplit_once(':').unwrap_or_default();
    ["127.0.0.1", "localhost", "[::1]"].contains(&name)
        && port.parse::<u16>().is_ok_and(|port| port > 0)
        && rest.len() <= 200
        && rest
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"/?=&.:_-%[]".contains(&c))
}

pub fn parse(saved: &str) -> Result<Option<Choice>, String> {
    if saved.is_empty() || saved == "off" {
        return Ok(None);
    }
    let fields: Vec<_> = saved.split('|').collect();
    let [id, slot, workspace] = fields.as_slice() else {
        return Err("Invalid live voice selection.".into());
    };
    let slot = slot.parse().map_err(|_| "Invalid live voice key slot.")?;
    select(id, slot, workspace)?;
    let model = MODELS
        .iter()
        .find(|m| m.id == *id)
        .ok_or("Unknown live voice model.")?;
    Ok(Some(Choice {
        model,
        slot,
        workspace: (*workspace).into(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_round_trip_and_accept_no_key_and_no_address_but_this_computers() {
        let mut ids = std::collections::BTreeSet::new();
        for model in MODELS {
            assert!(ids.insert(model.id));
            let ws = match model.id {
                LOCAL => "ws://127.0.0.1:8080/v1/realtime?model=my-voice",
                _ if model.workspace() => "ws-abc123",
                _ => "",
            };
            let selected = select(model.id, 1, ws).unwrap();
            let decoded = parse(&selected).unwrap().unwrap();
            assert_eq!(decoded.model.id, model.id);
            assert_eq!(decoded.slot, 1);
            assert_eq!(decoded.workspace, ws);
            assert!(select(model.id, 0, ws).is_err());
        }
        assert!(ids.len() >= 12);
        assert!(ids.contains("gpt-live-1.2") && ids.contains("gemini-live-1"));
        assert!(parse("off").unwrap().is_none());
        for elsewhere in [
            "",
            "ws://evil.example:80/v1/realtime",
            "ws://127.0.0.1:80@evil.example/",
            "ws://127.0.0.1.evil.example:80/",
            "ws://evil.example/?a=127.0.0.1:80",
            "ws://evil.example\\@127.0.0.1:80/",
            "ws://192.168.1.20:8080/v1/realtime",
            "wss://127.0.0.1:8080/",
            "http://127.0.0.1:8080/",
            "ws://127.0.0.1/",
            "ws://127.0.0.1:8080/ x",
            "ws://127.0.0.1:8080/\nA=b",
        ] {
            assert!(select(LOCAL, 1, elsewhere).is_err(), "{elsewhere}");
        }
        for bad in [
            "gemini-live-1|0|",
            "gpt-live-1.2|1|sk-key",
            "gpt-live-1.2|1||",
            "bad|1|",
            "qwen3.8-omni-flash-realtime|1|test.com",
            "qwen3.8-omni-flash-realtime|1|a@b",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
