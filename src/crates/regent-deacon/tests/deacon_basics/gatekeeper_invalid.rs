//! A hand-edited `gatekeeper:` section that fails validation runs the layer
//! off. Status says so, with why, instead of reading like a plain "off"
//! (critic round 2 #18: doctor reported "off (opt-in)" for it).

use crate::gatekeeper_rpc::{call, config, fake, rig};
use regent_gatekeeper::Mode;
use serde_json::json;

#[tokio::test]
async fn an_invalid_section_is_reported_as_invalid_not_as_off() {
    let mut cfg = config(Mode::Shadow);
    cfg.gatekeeper.consent = false;
    let mut r = rig(cfg, Some(fake(200)), vec![]);
    let v = call(&mut r, "gatekeeper.status", json!({})).await;
    let s = &v["result"];
    assert_eq!(s["mode"], "off", "an invalid section never runs: {v}");
    assert!(
        s["invalid"].as_str().is_some_and(|why| !why.is_empty()),
        "{v}"
    );

    let mut fine = rig(config(Mode::Off), Some(fake(200)), vec![]);
    let v = call(&mut fine, "gatekeeper.status", json!({})).await;
    assert!(v["result"]["invalid"].is_null(), "{v}");
}
