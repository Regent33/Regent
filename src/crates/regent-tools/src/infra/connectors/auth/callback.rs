use super::page::Browser;
use reqwest::Url;
use std::sync::Arc;
use tokio::{
    io::AsyncReadExt,
    net::{TcpListener, TcpStream},
    task::JoinSet,
    time::{Duration, timeout},
};

/// The address, and the languages the browser prefers.
fn parse(bytes: &[u8], host: &str, expected: &str) -> Option<(String, String)> {
    let mut lines = std::str::from_utf8(bytes).ok()?.split("\r\n");
    let path = lines
        .next()?
        .strip_prefix("GET ")?
        .strip_suffix(" HTTP/1.1")?;
    if !path.starts_with("/callback?") || path.contains(['#', '\\', ' ']) {
        return None;
    }
    let heads: Vec<_> = lines.take_while(|v| !v.is_empty()).collect();
    let head = |name: &'static str| {
        heads.iter().filter_map(move |v| {
            let (k, v) = v.split_once(':')?;
            k.eq_ignore_ascii_case(name).then_some(v.trim())
        })
    };
    let mut hosts = head("host");
    if hosts.next() != Some(host) || hosts.next().is_some() {
        return None;
    }
    let url = Url::parse(&format!("http://{host}{path}")).ok()?;
    let field = |name: &str| {
        url.query_pairs()
            .filter(|(k, _)| k == name)
            .map(|(_, v)| v.into_owned())
            .collect::<Vec<_>>()
    };
    if field("state") != [expected]
        || field("iss").len() > 1
        || field("code").len() + field("error").len() != 1
    {
        return None;
    }
    let asked = head("accept-language").next().unwrap_or_default();
    Some((url.to_string(), asked.to_owned()))
}

async fn receive(stream: &mut TcpStream, host: &str, state: &str) -> Option<(String, String)> {
    let mut buf = [0; 16384];
    let mut n = 0;
    loop {
        let m = stream.read(&mut buf[n..]).await.ok()?;
        if m == 0 {
            return None;
        }
        n += m;
        if buf[..n].windows(4).any(|w| w == b"\r\n\r\n") {
            return parse(&buf[..n], host, state);
        }
    }
}

/// The address a browser is sent back to, `http://{host}/callback`, once it
/// comes with this `state`, and the browser, which waits to be shown how it
/// went. Anything else that knocks is ignored.
pub async fn listen(
    listener: TcpListener,
    host: String,
    state: String,
) -> Result<(String, Browser), String> {
    let wanted = Arc::new((host, state));
    let mut callers = JoinSet::new();
    loop {
        tokio::select! {
            came = listener.accept() => {
                let (stream, _) = came.map_err(|_| "Sign-in listener closed.")?;
                if callers.len() < CALLERS {
                    callers.spawn(answer(stream, Arc::clone(&wanted)));
                }
            }
            Some(done) = callers.join_next() => {
                if let Ok(Some(came)) = done {
                    return Ok(came);
                }
            }
        }
    }
}

/// How many may be on the line at once.
const CALLERS: usize = 64;

async fn answer(mut stream: TcpStream, wanted: Arc<(String, String)>) -> Option<(String, Browser)> {
    let heard = receive(&mut stream, &wanted.0, &wanted.1);
    let (url, asked) = timeout(Duration::from_secs(3), heard).await.ok()??;
    Some((url, Browser { stream, asked }))
}

#[cfg(test)]
mod tests {
    use super::super::page::Outcome;
    use super::*;
    use tokio::io::AsyncWriteExt;

    /// A browser opens spare connections and says nothing on them. Each held up
    /// the real one for three seconds, and a stranger's could end a sign-in.
    #[tokio::test]
    async fn a_silent_caller_holds_nobody_up() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let host = listener.local_addr().unwrap().to_string();
        let heard = tokio::spawn(listen(listener, host.clone(), "ok".into()));
        let mut silent = Vec::new();
        for _ in 0..5 {
            silent.push(TcpStream::connect(&host).await.unwrap());
        }
        let mut wrong = TcpStream::connect(&host).await.unwrap();
        wrong.write_all(b"GET / HTTP/1.1\r\n\r\n").await.unwrap();
        let mut browser = TcpStream::connect(&host).await.unwrap();
        let page = format!(
            "GET /callback?state=ok&code=A HTTP/1.1\r\nHost: {host}\r\nAccept-Language: de-AT,en;q=0.7\r\n\r\n"
        );
        browser.write_all(page.as_bytes()).await.unwrap();
        let url = timeout(Duration::from_secs(1), heard).await;
        let (url, waiting) = url.expect("held up").unwrap().unwrap();
        assert!(url.ends_with("state=ok&code=A"), "{url}");
        waiting.show(Outcome::Service("linear")).await;
        let mut shown = String::new();
        browser.read_to_string(&mut shown).await.unwrap();
        assert!(shown.contains("<h1>Verbunden</h1>") && shown.contains("kann Linear jetzt"));
    }

    #[test]
    fn accepts_only_one_local_callback_with_the_expected_state() {
        let host = "127.0.0.1:4242";
        let valid = "GET /callback?state=ok&code=A HTTP/1.1\r\nHost: 127.0.0.1:4242\r\n\r\n";
        assert!(parse(valid.as_bytes(), host, "ok").is_some());
        for wrong in [
            valid.replace("state=ok", "state=no"),
            valid.replace("code=A", "code=A&code=B"),
            valid.replace("state=ok", "state=ok&state=no"),
            valid.replace(host, "example.org"),
            valid.replace("callback", "other"),
        ] {
            assert!(parse(wrong.as_bytes(), host, "ok").is_none());
        }
    }
}
