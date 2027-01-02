pub mod ahead;
mod approval;
pub mod apps;
pub mod builds;
pub mod contracts;
pub mod declarations;
pub mod edit_match;
pub mod edit_report;
pub mod entities;
pub mod guard;
pub mod guard_outside;
pub mod hidden;
pub mod instant;
mod instant_around;
mod instant_hands;
mod instant_keys;
mod instant_named;
pub mod irreversible;
pub mod levels;
pub mod mouse;
pub mod named;
mod noted;
pub mod outside;
pub(crate) mod paths;
mod permissions;
pub mod placing;
pub mod pointing;
pub mod pressable;
pub mod reading;
mod refusal;
pub(crate) mod rich;
// Only Windows can set a field by its name so far.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) mod rows;
pub(crate) mod settings_pages;
pub(crate) mod signing;
pub mod sites;
mod spoken_numbers;
pub mod steps;
pub(crate) mod strokes;
pub use noted::{Noted, SAFETY};
mod typed;
#[cfg(windows)]
pub(crate) use typed::within;
pub(crate) use typed::{reads_instead, spared, without_ending};
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) mod values;
pub mod view;
pub mod windows;
