//! What config.yaml says about a chat's size reaches the agents.

use super::agent_template_from;
use crate::domain::config::DeaconConfig;
use regent_agent::AgentConfig;

fn config(yaml: &str) -> DeaconConfig {
    serde_yaml::from_str(yaml).unwrap()
}

#[test]
fn every_size_setting_is_taken_over_and_nothing_else() {
    let cfg = config(
        "context: {max_tokens: 64000, trigger_fraction: 0.6, protect_last_n: 4}\n\
         limits: {max_turn_tokens: 9000}\n",
    );
    let mut running = AgentConfig {
        source: "deacon".to_owned(),
        max_iterations: 7,
        ..AgentConfig::default()
    };
    running.take_limits(&agent_template_from(&cfg));
    assert_eq!(running.max_context_tokens, 64_000);
    assert_eq!(running.max_turn_tokens, Some(9_000));
    assert!((running.compression.trigger_fraction - 0.6).abs() < 1e-9);
    assert_eq!(running.compression.protect_last_n, 4);
    assert_eq!(
        (running.source.as_str(), running.max_iterations),
        ("deacon", 7)
    );
    // Taking a limit away again works as well as setting one.
    running.take_limits(&agent_template_from(&DeaconConfig::default()));
    assert_eq!(running.max_turn_tokens, None);
}
