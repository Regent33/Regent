//! How the `memory` and persona tools read a text argument, in one place.

use serde_json::Value;

/// A string argument, trimmed. Text with nothing visible in it counts as
/// absent: blank, but also only zero-width marks or a BOM, which `trim` keeps
/// and which let a `"\u{200B}"` set wipe a profile section. A value of another
/// type is its own error, not a "missing" one.
pub(crate) fn text_arg<'a>(args: &'a Value, key: &str) -> Result<Option<&'a str>, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.trim()).filter(|text| {
            text.chars()
                .any(|c| !c.is_whitespace() && !regent_kernel::is_invisible_or_control(c))
        })),
        Some(_) => Err(format!("`{key}` must be a string")),
    }
}
