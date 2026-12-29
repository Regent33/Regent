//! The frame channel to one VM's guest (`domain/vm.rs`) over its hvsocket: a
//! writer thread, a reader thread that hands each command its own frames,
//! and the proxy bridge. The guest has no network card: each connection to
//! its loopback proxy port arrives as `ProxyOpen` and is dialled here to
//! Regent's allow-only proxy, so its allowlist and blocked log hold in the VM.

use super::vm_socket::HvSocket;
use crate::domain::vm::{Frame, encode, read_frame};
use std::collections::HashMap;
use std::io::{BufReader, Write};
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::runtime::Handle;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// Each command's frames by its id; each proxy connection's bytes by its id.
type Routes<T> = Arc<Mutex<HashMap<u64, UnboundedSender<T>>>>;
/// The commands' routes, `None` once the channel has closed.
type Runs = Arc<Mutex<Option<HashMap<u64, UnboundedSender<Frame>>>>>;

pub(super) struct Bridge {
    out: mpsc::Sender<Vec<u8>>,
    runs: Runs,
    socket: Arc<HvSocket>,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Bridge {
    /// Serves the channel until it closes; proxy connections are dialled to
    /// `proxy` on `rt`.
    pub fn start(socket: HvSocket, proxy: SocketAddr, rt: Handle) -> Self {
        let socket = Arc::new(socket);
        let (out, queue) = mpsc::channel::<Vec<u8>>();
        let w = socket.clone();
        std::thread::spawn(move || {
            for bytes in queue {
                if (&*w).write_all(&bytes).is_err() {
                    break;
                }
            }
        });
        let runs = Runs::new(Mutex::new(Some(HashMap::new())));
        let (r, routes, tx) = (socket.clone(), runs.clone(), out.clone());
        std::thread::spawn(move || read_loop(&r, &routes, &tx, proxy, &rt));
        Self { out, runs, socket }
    }

    pub fn send(&self, frame: &Frame) {
        let _ = self.out.send(encode(frame));
    }

    /// Command `id`'s `Output` and `Exit` frames; the receiver ends when the
    /// channel closes. `None` if it already has.
    pub fn subscribe(&self, id: u64) -> Option<UnboundedReceiver<Frame>> {
        let (tx, rx) = unbounded_channel();
        lock(&self.runs).as_mut()?.insert(id, tx);
        Some(rx)
    }

    pub fn unsubscribe(&self, id: u64) {
        if let Some(runs) = lock(&self.runs).as_mut() {
            runs.remove(&id);
        }
    }

    /// Whether the channel has closed (the guest died or `close` ran).
    pub fn closed(&self) -> bool {
        lock(&self.runs).is_none()
    }

    /// Ends the channel: the reader stops and every waiting command sees it.
    pub fn close(&self) {
        self.socket.shutdown();
    }
}

fn read_loop(
    socket: &HvSocket,
    runs: &Runs,
    out: &mpsc::Sender<Vec<u8>>,
    proxy: SocketAddr,
    rt: &Handle,
) {
    let conns = Routes::<Vec<u8>>::default();
    let mut r = BufReader::new(socket);
    while let Ok(Some(frame)) = read_frame(&mut r) {
        match frame {
            Frame::Output { id, .. } | Frame::Exit { id, .. } => {
                if let Some(tx) = lock(runs).as_ref().and_then(|r| r.get(&id)) {
                    let _ = tx.send(frame);
                }
            }
            Frame::ProxyOpen { conn } => {
                let (tx, rx) = unbounded_channel();
                lock(&conns).insert(conn, tx);
                rt.spawn(pump(conn, proxy, rx, out.clone(), conns.clone()));
            }
            Frame::ProxyData { conn, bytes } => {
                if let Some(tx) = lock(&conns).get(&conn) {
                    let _ = tx.send(bytes);
                }
            }
            // Only the host sends these.
            Frame::Run { .. } | Frame::Kill { .. } => {}
        }
    }
    // Dropping the senders ends every waiting command and proxy connection;
    // a command subscribing later is told at once.
    *lock(runs) = None;
    lock(&conns).clear();
}

/// One guest connection to the proxy, both ways; an empty `ProxyData` closes
/// a direction.
async fn pump(
    conn: u64,
    proxy: SocketAddr,
    mut from_guest: UnboundedReceiver<Vec<u8>>,
    out: mpsc::Sender<Vec<u8>>,
    conns: Routes<Vec<u8>>,
) {
    let to_guest = |bytes: Vec<u8>| out.send(encode(&Frame::ProxyData { conn, bytes })).is_ok();
    if let Ok(stream) = TcpStream::connect(proxy).await {
        let (mut rd, mut wr) = stream.into_split();
        let up = async move {
            while let Some(b) = from_guest.recv().await {
                if b.is_empty() || wr.write_all(&b).await.is_err() {
                    break;
                }
            }
            let _ = wr.shutdown().await;
        };
        let down = async {
            let mut buf = vec![0; 32 * 1024];
            while let Ok(n @ 1..) = rd.read(&mut buf).await {
                if !to_guest(buf[..n].to_vec()) {
                    break;
                }
            }
            to_guest(Vec::new());
        };
        tokio::join!(up, down);
    } else {
        to_guest(Vec::new());
    }
    lock(&conns).remove(&conn);
}
