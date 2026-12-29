//! Every question the Gatekeeper layer asks, in one reviewable place. Each set
//! carries a version logged with every answer: changing an option list changes
//! what a confidence threshold means, so it bumps the version.

pub mod connection_test;
pub mod turn_setup;
pub mod turn_setup_label;
