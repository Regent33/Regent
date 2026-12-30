//! Every diagram Regent can draw, as the models are told of them. The App's
//! `shared/diagram/tests/catalogue.test.ts` checks each line of the list
//! against what it really draws.

/// One kind a line, by subject: `name {fields} what for`, under `[Subject]`.
pub const KINDS: &str = include_str!("../../../shared/contracts/diagrams.txt");

/// The kinds needed most.
const COMMON: &[&str] = &[
    "flow",
    "cycle",
    "timeline",
    "mindmap",
    "tree",
    "compare",
    "sequence",
    "bar",
    "pie",
    "grid",
    "breakdown",
    "steps",
    "plot",
    "figure",
    "state",
    "system",
    "code",
];

/// For whoever can't carry the whole list: the common kinds with their fields,
/// a line each, and the names of the others by subject. Both begin each line
/// with a line break.
#[must_use]
pub fn in_short() -> (String, String) {
    let (mut common, mut others) = (String::new(), String::new());
    for line in KINDS.lines() {
        if let Some(subject) = line.strip_prefix('[') {
            others.push_str(&format!("\n{}:", subject.trim_end_matches(']')));
        } else if let Some(name) = line.split(' ').next().filter(|name| !name.is_empty()) {
            if COMMON.contains(&name) {
                common.push_str(&format!("\n{line}"));
            } else {
                others.push_str(&format!(" {name}"));
            }
        }
    }
    (common, others)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_common_kinds_have_their_fields_and_the_rest_their_names() {
        let (common, others) = in_short();
        for name in COMMON {
            assert!(common.contains(&format!("\n{name} {{")), "{name}");
            assert!(!others.contains(&format!(" {name} ")), "{name} twice");
        }
        assert!(others.contains("\nPhysics: forces wave circuit"));
        assert!(!common.contains("\nforces {"));
        // Carried by every chat in the App and every live call.
        assert!(common.len() + others.len() < 6_000);
    }
}
