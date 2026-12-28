//! Whether something they named was left out: "set the arrival date and the
//! budget" got its date, "I set the arrival date" was said, and the turn was over
//! (2026-12-28). A field or a tick box that they named and no step touched is not
//! done yet, whatever the answer says.

use super::{Action, ComputerUseTool};
use crate::domain::entities::ToolContext;
use crate::domain::named::{in_whole_words, same};
use crate::domain::pressable::Thing;
use serde_json::Value;

/// Remembers what a step is about: the names it gives and the value it sets.
pub(super) fn touches(args: &Value, ctx: &ToolContext) {
    let says = |key: &str| args[key].as_str().filter(|text| !text.trim().is_empty());
    let names: Vec<&str> = ["target", "name", "to_target", "text"]
        .into_iter()
        .filter_map(says)
        .collect();
    // A key or a wheel has no name to give; a click without one could be any.
    let nameless = ["key", "scroll"].iter().any(|a| args["action"] == *a);
    if !(names.is_empty() && nameless) {
        ctx.outside().touch(&names);
    }
}

fn left_out<'a>(things: &'a [Thing], asked: &str, touched: &[String]) -> Vec<&'a str> {
    let mut left: Vec<&str> = things
        .iter()
        .filter(|t| t.enabled && !t.group && (t.holds.is_some() || t.on == Some(false)))
        .map(|t| t.name.trim())
        .filter(|name| same(name).chars().count() >= 3 && in_whole_words(asked, name))
        .filter(|name| {
            let is = |t: &String| in_whole_words(t, name) || in_whole_words(name, t);
            !touched.iter().any(is)
        })
        .collect();
    left.dedup();
    left
}

/// "Bold" in the languages Regent speaks.
const BOLD: [&str; 9] = [
    "bold", "negrita", "fett", "gras", "жирн", "粗体", "粗體", "加粗", "太字",
];

/// They asked for bold words, and there are none in a text with formatting.
fn not_bold(action: &Action, asked: &str) -> bool {
    let (Action::Type { html, .. } | Action::Set { html, .. }) = action else {
        return false;
    };
    let plain = html.as_ref().is_some_and(|html| !html.contains("<b>"));
    plain && BOLD.iter().any(|word| asked.contains(word))
}

impl ComputerUseTool {
    /// What is still to do, in words for the model.
    pub(super) async fn forgotten(&self, action: &Action, ctx: &ToolContext) -> Option<String> {
        let (asked, touched) = ctx.outside().asked_and_touched()?;
        if asked.is_empty() || touched.is_empty() {
            return None;
        }
        if not_bold(action, &asked) {
            return Some(
                "Your answer was not said yet: they asked for bold, and nothing in that text is \
                 between **. Set it again with the words they meant between **, then answer."
                    .into(),
            );
        }
        let things = self.eyes.pressable().await;
        let left = left_out(&things, &asked, &touched);
        (!left.is_empty()).then(|| {
            format!(
                "Your answer was not said yet: they also named {}, and nothing was done there. If \
                 that is still to do, do it now; then answer for all of it.",
                left.join(", ")
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bold_is_looked_for_where_it_was_asked_for() {
        let text = |html: Option<&str>| Action::Type {
            text: "Thursday at three".into(),
            html: html.map(str::to_owned),
        };
        let asked = "make the word thursday bold";
        assert!(not_bold(&text(Some("<p>Thursday at three</p>")), asked));
        assert!(!not_bold(
            &text(Some("<p><b>Thursday</b> at three</p>")),
            asked
        ));
        assert!(!not_bold(
            &text(Some("<p>Thursday</p>")),
            "write that it moved"
        ));
        assert!(
            !not_bold(&text(None), asked),
            "he presses the button himself"
        );
    }

    #[test]
    fn a_field_they_named_and_nobody_touched_is_left_out() {
        let field = |name: &str| Thing {
            name: name.into(),
            enabled: true,
            holds: Some(String::new()),
            ..Thing::default()
        };
        let tick = |name: &str, on| Thing {
            on: Some(on),
            holds: None,
            ..field(name)
        };
        let form = [
            field("To"),
            field("Arrival"),
            field("Budget"),
            tick("Breakfast", false),
            tick("Parking", true),
        ];
        let left = |asked: &str, touched: &[&str]| {
            let touched: Vec<String> = touched.iter().map(|t| (*t).to_owned()).collect();
            left_out(&form, asked, &touched).join(",")
        };
        let both = "set the arrival date to the 20th and the budget to seven";
        assert_eq!(left(both, &["Arrival", "2027-02-20"]), "Budget");
        assert_eq!(left(both, &["Arrival", "Budget slider"]), "");
        assert_eq!(
            left("three guests, with breakfast", &["Guests"]),
            "Breakfast"
        );
        // On already; a word of two letters; a value that was set.
        assert_eq!(left("with parking, to Ana", &["Guests"]), "");
        assert_eq!(
            left(
                "put breakfast in the wishes",
                &["Wishes", "Breakfast, please"]
            ),
            ""
        );
    }
}
