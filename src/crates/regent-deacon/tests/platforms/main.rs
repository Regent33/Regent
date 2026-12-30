//! Every messaging app but Telegram (that one is in `gateway_live`), and the
//! connectors, each played on this computer in its own wire format: a message
//! in, the answer out, files, a refused key, a rate limit, a lost connection.
//! Nothing leaves the machine.

mod apps;
mod asking;
mod discord;
#[path = "../stand_in/files.rs"]
mod files;
// The engine over a home of its own, and more than is needed here.
#[allow(dead_code)]
#[path = "../deacon_basics/helpers.rs"]
mod helpers;
mod mcp;
mod messages;
#[path = "../stand_in/mcp.rs"]
mod pretend_mcp;
mod recorded;
mod replies;
#[path = "../stand_in/server.rs"]
mod server;
mod town;
mod verifiers;
