//! Plain `http://` requests through the proxy, to a server on this computer
//! that says what it was sent.

use super::*;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// Answers each request with its own text, once.
async fn mirror() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            tokio::spawn(async move {
                let (mut got, mut chunk) = (Vec::new(), [0u8; 1024]);
                while !got.ends_with(b"end") {
                    match s.read(&mut chunk).await {
                        Ok(n @ 1..) => got.extend_from_slice(&chunk[..n]),
                        _ => return,
                    }
                }
                let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", got.len());
                let _ = s.write_all(&[head.as_bytes(), &got].concat()).await;
            });
        }
    });
    port
}

async fn ask(proxy: &Proxy, request: &str) -> String {
    let mut s = TcpStream::connect(proxy.addr()).await.unwrap();
    // In two pieces, as a slow program sends it.
    let (one, two) = request.as_bytes().split_at(request.len() / 2);
    s.write_all(one).await.unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    s.write_all(two).await.unwrap();
    let mut out = String::new();
    s.read_to_string(&mut out).await.unwrap();
    out
}

#[tokio::test]
async fn a_plain_request_is_passed_on_with_the_host_that_was_judged() {
    let port = mirror().await;
    let proxy = Proxy::start(Allowlist::new(["localhost", "127.0.0.1"]));
    let proxy = proxy.await.unwrap();
    let request = format!(
        "POST HTTP://localhost:{port}/a/b?c=http://d/ HTTP/1.1\r\nHost: other.test\r\n\
         Proxy-Connection: keep-alive\r\nProxy-Authorization: x\r\n y\r\nX-Own: 1\r\n\
         connection: keep-alive\r\nContent-Length: 3\r\n\r\nend"
    );
    let want = format!(
        "POST /a/b?c=http://d/ HTTP/1.1\r\nHost: localhost:{port}\r\nConnection: close\r\n\
         X-Own: 1\r\nContent-Length: 3\r\n\r\nend"
    );
    let out = ask(&proxy, &request).await;
    assert!(out.starts_with("HTTP/1.1 200 OK"), "{out}");
    assert!(out.ends_with(&want), "{out}");
    // Without a path.
    let bare = format!("GET http://127.0.0.1:{port} HTTP/1.1\r\nX: y\r\n\r\nend");
    let out = ask(&proxy, &bare).await;
    assert!(out.contains("GET / HTTP/1.1\r\n"), "{out}");
    assert!(proxy.blocked().is_empty());
}

/// The same rules as for a tunnel: the name, and where it leads.
#[tokio::test]
async fn a_plain_request_to_what_is_not_allowed_is_refused() {
    let port = mirror().await;
    let proxy = Proxy::start(Allowlist::new(["localhost"])).await.unwrap();
    let hosts = [
        // Listed, but it leads to this computer.
        format!("localhost:{port}"),
        format!("127.0.0.1:{port}"),
        format!("[::1]:{port}"),
        "[::1]".to_owned(),
        "169.254.169.254".to_owned(),
        "blocked.test".to_owned(),
    ];
    for host in &hosts {
        let request = format!("GET http://{host}/ HTTP/1.1\r\nHost: localhost\r\n\r\nend");
        let out = ask(&proxy, &request).await;
        assert!(out.starts_with("HTTP/1.1 403"), "{host}: {out}");
    }
    assert_eq!(proxy.blocked().len(), hosts.len());
}
