//! What Regent would tell a model about the window in front: the names of
//! what can be pressed, and how long Windows took to say so. Reads only.
//!
//!   cargo run -p regent-tools --example can_press
use regent_tools::domain::pressable::told;
use regent_tools::infra::screen::uia::pressable;
use std::time::Instant;

#[tokio::main]
async fn main() {
    for _ in 0..3 {
        let began = Instant::now();
        let things = pressable().await;
        let took = began.elapsed();
        println!("{} things in {took:?}", things.len());
        if let Some(text) = told(&things, 1500) {
            println!("{text}\n({} characters)\n", text.len());
        }
    }
}
