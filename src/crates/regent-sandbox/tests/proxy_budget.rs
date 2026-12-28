//! The proxy's budgets from the H plan ("Superior: secure and fast"): at
//! most 5 ms added per connection on loopback (p50 over 20), and no
//! throughput cap below 100 MB/s. Ignored by default; run alone:
//! `cargo test -p regent-sandbox --test proxy_budget -- --ignored --nocapture`.

use regent_sandbox::{Allowlist, Proxy};
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const RUNS: usize = 20;

/// `sink`: counts each connection's bytes and, after EOF, sends the count.
/// Otherwise echoes them back.
async fn server(sink: bool) -> SocketAddr {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = l.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            tokio::spawn(async move {
                let mut buf = vec![0u8; 64 * 1024];
                let mut total = 0u64;
                while let Ok(n @ 1..) = s.read(&mut buf).await {
                    total += n as u64;
                    if !sink && s.write_all(&buf[..n]).await.is_err() {
                        return;
                    }
                }
                let _ = s.write_all(&total.to_be_bytes()).await;
            });
        }
    });
    addr
}

/// A tunnel through the proxy's HTTP CONNECT, ready for bytes.
async fn tunnel(proxy: &Proxy, target: SocketAddr) -> TcpStream {
    let mut s = TcpStream::connect(proxy.addr()).await.unwrap();
    let req = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n\r\n");
    s.write_all(req.as_bytes()).await.unwrap();
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        let mut b = [0u8; 1];
        assert_eq!(s.read(&mut b).await.unwrap(), 1, "proxy closed");
        head.push(b[0]);
    }
    assert!(
        head.starts_with(b"HTTP/1.1 200"),
        "{}",
        String::from_utf8_lossy(&head)
    );
    s
}

/// Connect, send one byte, read it back.
async fn ping(mut s: TcpStream) {
    s.write_all(b"x").await.unwrap();
    let mut b = [0u8; 1];
    s.read_exact(&mut b).await.unwrap();
}

fn p50(mut v: Vec<Duration>) -> Duration {
    v.sort();
    v[v.len() / 2]
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "bench: run alone with --ignored"]
async fn budget_proxy_adds_at_most_5ms_per_connection() {
    let target = server(false).await;
    let proxy = Proxy::start(Allowlist::new(["127.0.0.1"])).await.unwrap();
    let (mut direct, mut proxied) = (Vec::new(), Vec::new());
    for i in 0..RUNS + 2 {
        let t = Instant::now();
        ping(TcpStream::connect(target).await.unwrap()).await;
        let d = t.elapsed();
        let t = Instant::now();
        ping(tunnel(&proxy, target).await).await;
        if i >= 2 {
            direct.push(d);
            proxied.push(t.elapsed());
        }
    }
    let (d, p) = (p50(direct), p50(proxied));
    let added = p.saturating_sub(d);
    println!("proxy per connection: direct {d:?}, proxied {p:?}, added {added:?}");
    assert!(added <= Duration::from_millis(5), "added {added:?}");
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "bench: run alone with --ignored"]
async fn budget_proxy_carries_at_least_100_mb_per_second() {
    let target = server(true).await;
    let proxy = Proxy::start(Allowlist::new(["127.0.0.1"])).await.unwrap();
    let mut s = tunnel(&proxy, target).await;
    let chunk = vec![7u8; 1024 * 1024];
    let mb = 256u64;
    let t = Instant::now();
    for _ in 0..mb {
        s.write_all(&chunk).await.unwrap();
    }
    s.shutdown().await.unwrap();
    let mut count = [0u8; 8];
    s.read_exact(&mut count).await.unwrap();
    let secs = t.elapsed().as_secs_f64();
    assert_eq!(u64::from_be_bytes(count), mb * 1024 * 1024);
    let rate = mb as f64 / secs;
    println!("proxy throughput: {rate:.0} MB/s ({mb} MB in {secs:.3} s)");
    assert!(rate >= 100.0, "{rate:.0} MB/s");
}
