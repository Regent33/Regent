//! `swarm.enabled` and `swarm.agents`.

use crate::domain::config::DeaconConfig;

#[test]
fn it_is_off_with_three_agents_and_not_written_until_changed() {
    let mut c = DeaconConfig::default();
    assert!(!c.swarm.enabled);
    assert_eq!(c.swarm.agents, 3);
    // Older builds refuse unknown keys: untouched, it stays unwritten.
    assert!(!serde_yaml::to_string(&c).unwrap().contains("swarm"));
    c.swarm.agents = 8;
    let yaml = serde_yaml::to_string(&c).unwrap();
    let back: DeaconConfig = serde_yaml::from_str(&yaml).unwrap();
    assert_eq!(back.swarm.agents, 8);
}

#[test]
fn a_number_that_makes_no_swarm_is_refused() {
    let mut swarm = DeaconConfig::default().swarm;
    for (agents, fine) in [(0, false), (1, false), (2, true), (20, true), (21, false)] {
        swarm.agents = agents;
        assert_eq!(swarm.validate().is_ok(), fine, "{agents}");
    }
    assert!(swarm.validate().unwrap_err().contains("2 to 20"));
}
