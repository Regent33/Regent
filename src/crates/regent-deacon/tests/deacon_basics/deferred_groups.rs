//! Jev's turn setup can only preload a deferred tool that belongs to a group
//! (`regent_gatekeeper::questions::turn_setup::GROUPS`), and a grouped tool
//! that is not deferred would waste a question. The two lists must match.

use regent_gatekeeper::questions::turn_setup::GROUPS;
use std::collections::BTreeSet;

#[test]
fn every_default_deferred_tool_is_in_a_gatekeeper_group_and_the_reverse() {
    let deferred: BTreeSet<String> = regent_deacon::ToolsConfig::default()
        .deferred
        .into_iter()
        .collect();
    let grouped: BTreeSet<String> = GROUPS
        .iter()
        .flat_map(|(_, _, tools)| tools.iter().map(|t| (*t).to_owned()))
        .collect();
    let ungrouped: Vec<_> = deferred.difference(&grouped).collect();
    let undeferred: Vec<_> = grouped.difference(&deferred).collect();
    assert!(
        ungrouped.is_empty(),
        "deferred but in no group: {ungrouped:?}"
    );
    assert!(
        undeferred.is_empty(),
        "grouped but not deferred: {undeferred:?}"
    );
    assert!(deferred.contains("setup_rea"), "REA setup stays deferred");
}

#[test]
fn setup_rea_is_a_real_core_tool_the_deacon_can_defer() {
    let catalog = regent_tools::core_catalog();
    assert!(catalog.names().iter().any(|n| n == "setup_rea"));
}
