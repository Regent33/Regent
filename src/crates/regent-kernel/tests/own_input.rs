//! A program that Regent starts gets none of what is sent to Regent.
//!
//! It used to get the same pipe. On Windows git then never began: it asks what
//! its input is, and gets no answer while the engine is reading from it. Every
//! coding task with full access stood still in a git project (2026-12-28).

use regent_kernel::own_input;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const AS_THE_ENGINE: &str = "REGENT_TEST_OWN_INPUT";

/// Not a test of its own: what the test below starts, with a pipe that stays
/// open. `sort` reads all of its input, on every system.
#[test]
fn engine() {
    if std::env::var_os(AS_THE_ENGINE).is_none() {
        return;
    }
    let mut lines = BufReader::new(own_input::take().unwrap()).lines();
    println!("\nfirst:{}", lines.next().unwrap().unwrap());
    // The engine always has a read waiting while its programs run.
    let waits = std::thread::spawn(move || lines.next().unwrap().unwrap());
    let program = Command::new("sort")
        .stdin(Stdio::inherit())
        .output()
        .unwrap();
    println!("\nprogram:{}", String::from_utf8_lossy(&program.stdout));
    println!("\nsecond:{}", waits.join().unwrap());
}

#[test]
fn a_program_finds_an_empty_input_and_the_engine_keeps_its_own() {
    let mut engine = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "engine", "--nocapture", "--test-threads=1"])
        .env(AS_THE_ENGINE, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = engine.stdin.take().unwrap();
    writeln!(pipe, "one").unwrap();
    let mut said = BufReader::new(engine.stdout.take().unwrap());
    let heard = std::thread::spawn(move || {
        let mut all = String::new();
        while !all.contains("program:") && said.read_line(&mut all).unwrap_or(0) > 0 {}
        (all, said)
    });
    within(&mut engine, || heard.is_finished());
    let (mut all, mut said) = heard.join().unwrap();
    writeln!(pipe, "two").unwrap();
    said.read_to_string(&mut all).unwrap();
    assert!(engine.wait().unwrap().success(), "{all}");
    assert!(all.contains("\nfirst:one"), "{all}");
    assert!(all.contains("\nsecond:two"), "{all}");
    let program = all.split("\nprogram:").nth(1).unwrap();
    assert_eq!(program.lines().next(), Some(""), "{all}");
}

fn within(engine: &mut Child, done: impl Fn() -> bool) {
    let started = Instant::now();
    while !done() {
        if started.elapsed() > Duration::from_secs(20) {
            engine.kill().unwrap();
            panic!("the program waits for the engine's input");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}
