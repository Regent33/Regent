use crate::domain::entities::{JsonRpcMessage, JsonRpcPacket};
use crate::domain::errors::McpError;

pub fn encode_message(message: &JsonRpcMessage) -> Result<String, McpError> {
    serde_json::to_string(message).map_err(|error| McpError::Serialization(error.to_string()))
}

pub fn encode_packet(packet: &JsonRpcPacket) -> Result<String, McpError> {
    serde_json::to_string(packet).map_err(|error| McpError::Serialization(error.to_string()))
}

pub fn decode_message(raw: &str) -> Result<JsonRpcMessage, McpError> {
    match decode_packet(raw)? {
        JsonRpcPacket::Single(message) => Ok(message),
        JsonRpcPacket::Batch(_) => Err(McpError::Protocol(
            "expected a single JSON-RPC message".to_owned(),
        )),
    }
}

pub fn decode_packet(raw: &str) -> Result<JsonRpcPacket, McpError> {
    serde_json::from_str(raw).map_err(|error| McpError::Serialization(error.to_string()))
}

/// Every message in an answer, in order: plain JSON, or a stream of events.
/// A server may send notices before the reply itself.
pub fn decode_streamable_body(raw: &str) -> Result<Vec<JsonRpcMessage>, McpError> {
    let messages = |raw: &str| {
        decode_packet(raw).map(|packet| match packet {
            JsonRpcPacket::Single(message) => vec![message],
            JsonRpcPacket::Batch(messages) => messages,
        })
    };
    if raw.trim_start().starts_with(['{', '[']) {
        return messages(raw);
    }
    // An event ends at an empty line, and its data may take several.
    let mut all = Vec::new();
    for event in raw.replace("\r\n", "\n").split("\n\n") {
        let lines = event.lines().filter_map(|line| line.strip_prefix("data:"));
        let data = lines.map(str::trim).collect::<Vec<_>>().join("\n");
        if !data.is_empty() {
            all.extend(messages(&data)?);
        }
    }
    Ok(all)
}
