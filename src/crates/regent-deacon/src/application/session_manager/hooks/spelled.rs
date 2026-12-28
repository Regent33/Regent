/// A card shows what will run: a character that would hide or reorder part of
/// it is written out, on every client at once.
pub(super) fn spell_out_all(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::String(text) => *text = regent_kernel::spell_out(text),
        serde_json::Value::Array(items) => items.iter_mut().for_each(spell_out_all),
        serde_json::Value::Object(fields) => fields.values_mut().for_each(spell_out_all),
        _ => {}
    }
}
