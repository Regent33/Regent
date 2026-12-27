//! A provider on this computer for tests: it takes a while to connect to and
//! to answer, sends its sound bit by bit, and counts connections. One thread
//! each, so a test can block on it like the real thing.
use std::cell::RefCell;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

thread_local! {
    /// Where this test's requests go.
    pub static HERE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// One provider's timing, and what it answers.
#[derive(Clone, Copy)]
pub struct Provider {
    /// Before a new connection can be used (TCP and TLS on a real network).
    pub connect: Duration,
    /// Before the first byte of an answer.
    pub think: Duration,
    /// Between two of its `pieces`.
    pub gap: Duration,
    pub pieces: &'static [&'static [u8]],
    /// The answer breaks off after its pieces.
    pub breaks: bool,
}

impl Provider {
    pub const QUICK: Self = Self {
        connect: Duration::ZERO,
        think: Duration::ZERO,
        gap: Duration::ZERO,
        pieces: &[b"{\"text\":\"Heard.\"}"],
        breaks: false,
    };
}

pub struct StandIn {
    pub connections: Arc<AtomicUsize>,
    /// "POST /path" of each request, and whether a key came along.
    pub asked: Arc<Mutex<Vec<(String, bool)>>>,
}

impl StandIn {
    /// Starts one, and sends this thread's requests to it.
    pub fn start(provider: Provider) -> Self {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let here = format!("http://{}", listener.local_addr().unwrap());
        HERE.set(Some(here));
        let connections = Arc::new(AtomicUsize::new(0));
        let asked = Arc::new(Mutex::new(Vec::new()));
        let (count, seen) = (Arc::clone(&connections), Arc::clone(&asked));
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                count.fetch_add(1, Ordering::SeqCst);
                let seen = Arc::clone(&seen);
                std::thread::spawn(move || {
                    std::thread::sleep(provider.connect);
                    let mut reader = BufReader::new(stream.try_clone().unwrap());
                    let mut out = stream;
                    while let Some(head) = request(&mut reader) {
                        let is_head = head.0.starts_with("HEAD");
                        seen.lock().unwrap().push(head);
                        let sent = match is_head {
                            true => out.write_all(b"HTTP/1.1 404 No\r\ncontent-length: 0\r\n\r\n"),
                            false => answer(&mut out, provider),
                        };
                        if sent.is_err() || (!is_head && provider.breaks) {
                            return;
                        }
                    }
                });
            }
        });
        Self { connections, asked }
    }

    pub fn opened(&self) -> usize {
        self.connections.load(Ordering::SeqCst)
    }
}

/// Reads one request to its end.
fn request(reader: &mut BufReader<TcpStream>) -> Option<(String, bool)> {
    let line = |reader: &mut BufReader<TcpStream>| {
        let mut line = String::new();
        (reader.read_line(&mut line).ok()? > 0).then(|| line.trim_end().to_owned())
    };
    let first = line(reader)?;
    let (mut length, mut chunked, mut signed) = (0, false, false);
    loop {
        let header = line(reader)?.to_ascii_lowercase();
        if header.is_empty() {
            break;
        }
        signed |= header.starts_with("authorization:") || header.starts_with("xi-api-");
        chunked |= header.starts_with("transfer-encoding: chunked");
        if let Some(n) = header.strip_prefix("content-length:") {
            length = n.trim().parse().unwrap();
        }
    }
    while chunked {
        let size = usize::from_str_radix(&line(reader)?, 16).unwrap();
        reader.read_exact(&mut vec![0; size + 2]).ok()?;
        chunked = size > 0;
    }
    reader.read_exact(&mut vec![0; length]).ok()?;
    let mut words = first.split(' ');
    let asked = format!("{} {}", words.next()?, words.next()?);
    Some((asked, signed))
}

fn answer(out: &mut TcpStream, provider: Provider) -> std::io::Result<()> {
    std::thread::sleep(provider.think);
    out.write_all(b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n")?;
    for (i, piece) in provider.pieces.iter().enumerate() {
        if i > 0 {
            std::thread::sleep(provider.gap);
        }
        let mut chunk = format!("{:x}\r\n", piece.len()).into_bytes();
        chunk.extend_from_slice(piece);
        chunk.extend_from_slice(b"\r\n");
        out.write_all(&chunk)?;
    }
    if provider.breaks {
        return Ok(());
    }
    out.write_all(b"0\r\n\r\n")
}
