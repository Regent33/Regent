//! `regent-gateway` for real: the program itself, over a home of its own, with
//! a pretend Telegram and a pretend model host on this computer.

#[path = "../stand_in/files.rs"]
mod files;
// Its moods are for `tests/platforms`.
#[allow(dead_code)]
#[path = "../stand_in/mcp.rs"]
mod pretend_mcp;
mod rig;
mod same_model;
#[path = "../stand_in/server.rs"]
mod server;
mod standins;
mod switch;
mod telegram;
mod telegram_trouble;
