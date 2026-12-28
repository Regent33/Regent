//! What Regent knows about you, as a part of the memory graph. It is written on
//! the Agents page (`about.*`), a paragraph or a list item to a point. The graph
//! showed none of it, though its key had colours for goals and preferences.

use regent_graph::{MemoryEdge, MemoryGraph, MemoryNode};
use regent_store::Store;

/// The point in the middle. The App puts its own word for "you" on it.
pub(super) const YOU: &str = "about:you";

/// Each text on the Agents page, and the kind its points have on the graph.
const FACETS: [(&str, &str); 5] = [
    ("identity", "user"),
    ("preferences", "preference"),
    ("habits", "habit"),
    ("constraints", "constraint"),
    ("goals", "goal"),
];

/// Lines that say something: no blank ones, and no headings over a list.
fn points(text: &str) -> impl Iterator<Item = &str> {
    text.lines().map(str::trim).filter(|line| {
        let words = line.trim_end_matches(['*', '_', ' ']);
        !words.is_empty() && !line.starts_with('#') && !words.ends_with(':')
    })
}

fn node(id: String, kind: &str, name: &str, content: &str) -> MemoryNode {
    MemoryNode {
        id,
        kind: kind.to_owned(),
        name: name.to_owned(),
        content: content.to_owned(),
        pinned: true,
        // It has no day of its own, so the timeline leaves it out.
        created_at: 0.0,
    }
}

/// Puts you in the middle of `graph`: the points of the agent in use, and the
/// memories about you that were there already.
pub(super) fn add_you(graph: &mut MemoryGraph, store: &Store) {
    let mut about: Vec<String> = graph
        .nodes
        .iter()
        .filter(|n| n.kind == "user")
        .map(|n| n.id.clone())
        .collect();
    for (facet, kind) in FACETS {
        let text = store
            .get_persona(&format!("about.{facet}"))
            .unwrap_or_default();
        for (n, point) in points(&text).enumerate() {
            let id = format!("about:{facet}:{n}");
            graph.nodes.push(node(id.clone(), kind, "", point));
            about.push(id);
        }
    }
    if about.is_empty() {
        return;
    }
    graph.nodes.push(node(YOU.to_owned(), "entity", "You", ""));
    graph.edges.extend(about.into_iter().map(|dst| MemoryEdge {
        src: YOU.to_owned(),
        dst,
        relation: "about_you".to_owned(),
        weight: 1.0,
    }));
}

#[cfg(test)]
#[path = "tests/about_graph.rs"]
mod tests;
