//! Does a page get a packet out? Real listeners, and a browser without the
//! lock first, which shows that the page's tries work.

use super::*;
use crate::infra::network::{NetworkGuard, lock_flags};
use crate::infra::test_support::env_read;
use std::net::UdpSocket;
use std::path::Path;

const TRIES: [&str; 5] = [
    "page",
    "frame",
    "empty frame",
    "transport",
    "worker's transport",
];

/// WebRTC from the page, a frame with a page of its own and an empty frame;
/// WebTransport from the page and a worker. One port each.
fn page(ports: &[u16]) -> String {
    let rtc = |on: &str, port: u16| {
        format!(
            "(async()=>{{const pc=new {on}.RTCPeerConnection();pc.createDataChannel('x');\
             await pc.setLocalDescription(await pc.createOffer());\
             await pc.setRemoteDescription({{type:'answer',sdp:['v=0','o=- 1 2 IN IP4 127.0.0.1','s=-','t=0 0',\
             'a=group:BUNDLE 0','m=application 9 UDP/DTLS/SCTP webrtc-datachannel','c=IN IP4 0.0.0.0',\
             'a=ice-ufrag:abcd','a=ice-pwd:aaaaaaaaaaaaaaaaaaaaaaaa',\
             'a=fingerprint:sha-256 '+Array(32).fill('AB').join(':'),'a=setup:active','a=mid:0','a=sctp-port:5000',\
             'a=candidate:1 1 udp 2130706431 127.0.0.1 {port} typ host',''].join('\\r\\n')}})}})().catch(()=>{{}});"
        )
    };
    let transport = |port: u16| {
        format!(
            "try{{new WebTransport('https://127.0.0.1:{port}/').ready.catch(()=>{{}})}}catch{{}}"
        )
    };
    let framed = serde_json::to_string(&format!("<script>{}</script>", rtc("window", ports[1])))
        .unwrap()
        .replace("</", "<\\/");
    let worker = serde_json::to_string(&transport(ports[4])).unwrap();
    format!(
        "<!doctype html><body><script>{page}\
         const f=document.createElement('iframe');f.srcdoc={framed};document.body.append(f);\
         const e=document.createElement('iframe');document.body.append(e);{empty}{transport}\
         new Worker(URL.createObjectURL(new Blob([{worker}])));</script>",
        page = rtc("window", ports[0]),
        empty = rtc("e.contentWindow", ports[2]),
        transport = transport(ports[3]),
    )
}

/// Which tries reached their listener.
async fn heard(dir: &Path, flags: &[String], guarded: bool) -> Vec<&'static str> {
    let listeners = TRIES.map(|_| UdpSocket::bind("127.0.0.1:0").unwrap());
    let ports: Vec<u16> = listeners
        .iter()
        .map(|l| l.local_addr().unwrap().port())
        .collect();
    let index = dir.join("index.html");
    std::fs::write(&index, page(&ports)).unwrap();
    let browser = Browser::start(640, 360, flags).await.expect("launch");
    let tab = browser.open_page().await.expect("page");
    let _guard = match guarded {
        true => Some(NetworkGuard::install(&tab, dir.into()).await.unwrap()),
        false => None,
    };
    let url = url::Url::from_file_path(&index).unwrap();
    tab.call("Page.navigate", json!({"url": url.as_str()}))
        .await
        .unwrap();
    tokio::time::sleep(Duration::from_secs(3)).await;
    let reached = |l: &UdpSocket| {
        l.set_nonblocking(true).unwrap();
        l.recv(&mut [0; 2048]).is_ok()
    };
    let all = TRIES.iter().zip(&listeners);
    all.filter(|(_, l)| reached(l)).map(|(t, _)| *t).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn no_packet_leaves_the_locked_browser() {
    let _env = env_read().await;
    if discover_browser().is_err() {
        eprintln!("skipped: no Chrome/Edge/Chromium found");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    // Only this computer may be reached, also by the browser itself.
    let local = ["--host-resolver-rules=MAP * ~NOTFOUND , EXCLUDE 127.0.0.1".to_owned()];
    let open = heard(dir.path(), &local, false).await;
    // Brave makes no such call to this computer by itself.
    if open.is_empty() {
        return eprintln!("skipped: this browser keeps them in without a lock");
    }
    assert_eq!(open, TRIES, "without a lock every try arrives");
    // Each half of the lock holds by itself. The dead proxy is what stops a worker.
    let flags = heard(dir.path(), &lock_flags(None), false).await;
    assert!(flags.is_empty(), "past the flags: {flags:?}");
    let taken = heard(dir.path(), &local, true).await;
    assert_eq!(taken, ["worker's transport"], "past the page's script");
    let both = heard(dir.path(), &lock_flags(None), true).await;
    assert!(both.is_empty(), "past the lock: {both:?}");
}
