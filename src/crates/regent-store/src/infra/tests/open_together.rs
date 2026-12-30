//! The App, the terminal and the gateway start at the same moment.

use crate::Store;
use std::sync::{Arc, Barrier};

/// One in ten died in a new home: "duplicate column name: workspace"
/// (GitHub's Mac, 2026-12-28).
#[test]
fn many_that_open_a_new_store_at_once_all_get_it() {
    const MANY: usize = 8;
    for _ in 0..12 {
        let home = tempfile::tempdir().unwrap();
        let path = home.path().join("state.db");
        let start = Arc::new(Barrier::new(MANY));
        let all: Vec<_> = (0..MANY)
            .map(|_| {
                let (path, start) = (path.clone(), Arc::clone(&start));
                std::thread::spawn(move || {
                    start.wait();
                    Store::open(&path).map(|_| ()).map_err(|e| e.to_string())
                })
            })
            .collect();
        for one in all {
            assert_eq!(one.join().unwrap(), Ok(()));
        }
    }
}
