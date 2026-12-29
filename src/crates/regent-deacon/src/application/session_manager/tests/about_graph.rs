use super::*;

fn empty() -> MemoryGraph {
    MemoryGraph {
        nodes: Vec::new(),
        edges: Vec::new(),
    }
}

#[test]
fn goals_and_preferences_are_on_the_graph_around_you() {
    let store = Store::open_in_memory().unwrap();
    store
        .set_persona(
            "about.goals",
            "## This year\nOpen a second bakery.\n\nLearn to swim.",
        )
        .unwrap();
    store
        .set_persona(
            "about.preferences",
            "**How to answer:**\n- Short answers\n* No jargon",
        )
        .unwrap();
    let mut graph = empty();
    graph
        .nodes
        .push(node("node_1".into(), "user", "", "Runs a bakery"));
    add_you(&mut graph, &store);

    let of = |kind: &str| -> Vec<&str> {
        let same = graph.nodes.iter().filter(|n| n.kind == kind);
        same.map(|n| n.content.as_str()).collect()
    };
    assert_eq!(of("goal"), ["Open a second bakery.", "Learn to swim."]);
    assert_eq!(of("preference"), ["- Short answers", "* No jargon"]);
    // Every point and the memory that was there hang on "You".
    assert_eq!(graph.edges.len(), 5);
    assert!(graph.edges.iter().all(|e| e.src == YOU));
}

#[test]
fn somebody_he_knows_nothing_about_is_not_on_it() {
    let mut graph = empty();
    add_you(&mut graph, &Store::open_in_memory().unwrap());
    assert!(graph.nodes.is_empty() && graph.edges.is_empty());
}
