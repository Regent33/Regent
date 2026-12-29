//! Butler Point: see the screen and point at what the owner asked about.

pub mod capture;
pub(crate) mod desktop_eyes;
mod follow;
mod glance;
pub(crate) mod hidden;
mod locate;
mod point_answer;
pub mod point_at;
pub mod popups;
#[cfg_attr(not(windows), path = "read_text_other.rs")]
mod read_text;
mod share;
mod surely;
pub(super) mod voice;
pub use voice::bind_call;
pub mod uia;

pub use desktop_eyes::{DesktopEyes, register_point_tool};
pub use hidden::{SUPPORTED as CAN_HIDE_APPS, hidden_apps, hide_apps, open_apps};
pub use locate::locate;
pub(super) use locate::locate_where;
pub use point_answer::Located;
pub use share::{screen_shared, share_marker};
pub use surely::locate_surely;
