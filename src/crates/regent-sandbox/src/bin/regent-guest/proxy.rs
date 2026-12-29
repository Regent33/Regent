//! Carry guest loopback requests to the host's allowlist proxy exclusively.
use crate::{route::Route, runtime::Wire};
use regent_sandbox::Frame;
use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

type Routes = HashMap<u64, Route>;
const IDLE: Duration = Duration::from_secs(90);

#[derive(Clone, Default)]
pub struct Relay(Arc<Mutex<Routes>>);

impl Relay {
    pub fn start(listener: TcpListener, wire: Wire) -> Self {
        let relay = Self::default();
        let routes = relay.clone();
        thread::spawn(move || {
            for (conn, stream) in (1u64..).zip(listener.incoming()) {
                let Ok(stream) = stream else { break };
                let Ok((route, rx)) = Route::new(&stream) else {
                    continue;
                };
                {
                    let mut map = routes.0.lock().unwrap();
                    if map.len() >= 32 {
                        continue;
                    }
                    map.insert(conn, route);
                }
                let (owner, wire) = (routes.clone(), wire.clone());
                thread::spawn(move || {
                    let _ = pump(stream, conn, rx, &wire);
                    owner.0.lock().unwrap().remove(&conn);
                });
            }
        });
        relay
    }

    pub fn receive(&self, conn: u64, bytes: Vec<u8>) {
        if let Some(route) = self.0.lock().unwrap().get(&conn) {
            route.receive(bytes);
        }
    }
}

fn pump(
    mut local: TcpStream,
    conn: u64,
    rx: mpsc::Receiver<Vec<u8>>,
    wire: &Wire,
) -> io::Result<()> {
    local.set_read_timeout(Some(IDLE))?;
    local.set_write_timeout(Some(IDLE))?;
    let mut reply = local.try_clone()?;
    wire.send(Frame::ProxyOpen { conn });
    thread::scope(|scope| {
        scope.spawn(move || {
            while let Ok(data) = rx.recv_timeout(IDLE) {
                if data.is_empty() || reply.write_all(&data).is_err() {
                    break;
                }
            }
            let _ = reply.shutdown(Shutdown::Write);
        });
        let mut chunk = [0; 16 * 1024];
        while let Ok(n @ 1..) = local.read(&mut chunk) {
            wire.send(Frame::ProxyData {
                conn,
                bytes: chunk[..n].to_vec(),
            });
        }
        wire.send(Frame::ProxyData {
            conn,
            bytes: Vec::new(),
        });
    });
    Ok(())
}
