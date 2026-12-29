//! A bounded input queue lets PID 1 handle timeouts and reap orphans even
//! while the host is silent. Losing either end terminates the utility VM.
use crate::{commands::Running, proxy::Relay};
use regent_sandbox::domain::vm::{Frame, Stream, encode, read_frame};
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

#[derive(Clone)]
pub struct Wire(Arc<Mutex<File>>);

impl Wire {
    pub fn send(&self, frame: Frame) {
        let bytes = encode(&frame);
        if self.0.lock().unwrap().write_all(&bytes).is_err() {
            std::process::exit(1);
        }
    }

    pub fn diagnostic(&self, id: u64, message: &str) {
        self.send(Frame::Output {
            id,
            stream: Stream::Stderr,
            bytes: message.as_bytes().to_vec(),
        });
    }
}

pub fn serve(socket: File, listener: TcpListener) -> io::Result<()> {
    let wire = Wire(Arc::new(Mutex::new(socket.try_clone()?)));
    let relay = Relay::start(listener, wire.clone());
    let (tx, rx) = mpsc::sync_channel(16);
    thread::spawn(move || {
        let mut input = BufReader::new(socket);
        while let Ok(Some(frame)) = read_frame(&mut input) {
            if tx.send(frame).is_err() {
                return;
            }
        }
        // Even a blocked write or an unresponsive child must not keep PID 1
        // alive after host disconnect. VM teardown releases all processes.
        std::process::exit(1);
    });
    let mut runs = HashMap::<u64, Running>::new();
    loop {
        match rx.recv_timeout(Duration::from_millis(if runs.is_empty() {
            500
        } else {
            10
        })) {
            Ok(Frame::Run {
                id,
                cmd,
                cwd,
                env,
                timeout_ms,
            }) => {
                if runs.contains_key(&id) {
                    return Err(io::Error::other("duplicate command"));
                }
                if runs.len() >= 8 {
                    wire.diagnostic(id, "The guest is at its command limit.\n");
                    wire.send(Frame::Exit { id, code: 125 });
                } else {
                    match Running::start(id, cmd, cwd, env, timeout_ms, &wire) {
                        Ok(run) => {
                            runs.insert(id, run);
                        }
                        Err(err) => {
                            wire.diagnostic(id, &format!("Guest refused command: {err}\n"));
                            wire.send(Frame::Exit { id, code: 126 });
                        }
                    }
                }
            }
            Ok(Frame::Kill { id }) => {
                if let Some(run) = runs.get_mut(&id) {
                    run.kill()?;
                }
            }
            Ok(Frame::ProxyData { conn, bytes }) => relay.receive(conn, bytes),
            Ok(_) => return Err(io::Error::other("invalid host frame")),
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
        }
        for run in runs.values_mut() {
            run.check_timeout()?;
        }
        // This is the only waiter after boot. It also reaps orphans from
        // commands that fork and disassociate from the process group.
        loop {
            let mut status = 0;
            // SAFETY: waitpid writes to a valid status word.
            let pid = unsafe { libc::waitpid(-1, &mut status, libc::WNOHANG) };
            if pid <= 0 {
                break;
            }
            let id = runs
                .iter()
                .find_map(|(id, r)| (r.pid == pid).then_some(*id));
            if let Some(id) = id {
                let run = runs.remove(&id).unwrap();
                run.finish(id, status, &wire)?;
            }
        }
    }
}
