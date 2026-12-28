//! The guest has no network card: only loopback, and the proxy bridge to
//! Regent's allow-only proxy. No internet is used: the allowed target is an
//! echo server on the host's 127.0.0.1.

use crate::support::*;
use regent_sandbox::VmSession;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn echo_server() -> u16 {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            tokio::spawn(async move {
                let mut buf = [0u8; 256];
                while let Ok(n @ 1..) = s.read(&mut buf).await {
                    if s.write_all(&buf[..n]).await.is_err() {
                        break;
                    }
                }
            });
        }
    });
    port
}

/// `CONNECT target` through the guest's proxy port, then a line.
fn connect(target: &str) -> String {
    format!(
        "(printf 'CONNECT {target} HTTP/1.1\\r\\nHost: x\\r\\n\\r\\n'; sleep 1; echo ping; sleep 1) \
         | nc -w 3 127.0.0.1 3128"
    )
}

#[tokio::test]
#[ignore = "starts a VM; needs REGENT_VM_TEST_IMAGE"]
async fn the_guest_reaches_only_the_proxy() {
    let echo = echo_server().await;
    let f = fixture();
    let p = proxy(&["127.0.0.1"]).await;
    let vm = host(&f, &p).start_vm(&f.spec()).await.unwrap();
    // No interface but loopback, no route, and a direct connection (proxy
    // variables ignored) goes nowhere.
    let cmd = "ls /sys/class/net; ip route; nc -w 2 1.1.1.1 80 </dev/null; echo nc=$?; \
               wget -Y off -T 2 -O- http://1.1.1.1/; echo wget=$?";
    let out = run(&vm, cmd).await;
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    assert_eq!(stdout, "lo\nnc=1\nwget=1\n", "{stderr}");
    assert!(stderr.contains("Network unreachable"), "{stderr}");
    // An allowed target, through the bridge and the proxy.
    let out = text(
        &run(&vm, &connect(&format!("127.0.0.1:{echo}")))
            .await
            .stdout,
    );
    assert!(
        out.starts_with("HTTP/1.1 200") && out.ends_with("ping\n"),
        "{out:?}"
    );
    // Anything else is refused by the proxy, and logged.
    let out = text(&run(&vm, &connect("denied.example:443")).await.stdout);
    assert!(out.starts_with("HTTP/1.1 403"), "{out:?}");
    assert!(
        p.blocked().iter().any(|b| b.host == "denied.example"),
        "{:?}",
        p.blocked()
    );
    vm.release().await;
}
