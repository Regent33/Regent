//! A connector's tools as the owner chooses from them in Settings.

use super::{
    Server,
    catalog::{Schema, load},
    modelling, paid,
};
use serde_json::{Value, json};
use std::path::Path;

/// The first sentence, whatever lines it was broken into, or a good piece of it.
/// It ends before a capital letter: "e.g. a cube" and "bpy.ops" end nothing.
fn first_sentence(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut said = String::new();
    for (i, word) in words.iter().enumerate() {
        if i > 0 {
            said.push(' ');
        }
        said.push_str(word);
        let next = words.get(i + 1).and_then(|next| next.chars().next());
        if word.ends_with(['.', '!', '?']) && next.is_some_and(char::is_uppercase) {
            break;
        }
    }
    match said.chars().count() > 160 {
        true => said.chars().take(159).chain(['…']).collect(),
        false => said,
    }
}

/// What the owner chooses from: each tool, the start of what it says of itself,
/// and whether it says that it only reads.
pub fn offered(home: &Path, name: &str, s: &Server) -> Option<Vec<Value>> {
    let one = |(tool, schema): (String, Schema)| {
        let about = first_sentence(&schema.description);
        let reads = schema.read_only || modelling::only_looks(s, &tool);
        let paid = !reads && paid::by(s, &tool, &schema.description).is_some();
        json!({"name": tool, "about": about, "reads": reads, "paid": paid})
    };
    load(home, name, s).map(|tools| tools.into_iter().map(one).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_says_in_one_whole_sentence_what_it_does() {
        let said = "Generate a whole world with Atlas and import it as splats (a\nbackdrop). Paid.";
        let whole = "Generate a whole world with Atlas and import it as splats (a backdrop).";
        assert_eq!(first_sentence(said), whole);
        assert_eq!(
            first_sentence("Runs bpy.ops code, e.g. a cube"),
            "Runs bpy.ops code, e.g. a cube"
        );
        assert_eq!(first_sentence(&"a".repeat(300)).chars().count(), 160);
        assert_eq!(first_sentence(""), "");
    }
}
