use reqwest::Url;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::{Duration, timeout},
};

fn parse(bytes: &[u8], host: &str, expected: &str) -> Option<String> {
    let mut lines = std::str::from_utf8(bytes).ok()?.split("\r\n");
    let path = lines
        .next()?
        .strip_prefix("GET ")?
        .strip_suffix(" HTTP/1.1")?;
    if !path.starts_with("/callback?") || path.contains(['#', '\\', ' ']) {
        return None;
    }
    let mut hosts = lines.take_while(|v| !v.is_empty()).filter_map(|v| {
        let (k, v) = v.split_once(':')?;
        k.eq_ignore_ascii_case("host").then_some(v.trim())
    });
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
    Some(url.to_string())
}

async fn receive(stream: &mut TcpStream, host: &str, state: &str) -> Option<String> {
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
/// comes with this `state`. Anything else that knocks is ignored.
pub async fn listen(listener: TcpListener, host: String, state: String) -> Result<String, String> {
    loop {
        let (mut stream, _) = listener
            .accept()
            .await
            .map_err(|_| "Sign-in listener closed.")?;
        let Ok(Some(url)) =
            timeout(Duration::from_secs(3), receive(&mut stream, &host, &state)).await
        else {
            continue;
        };
        let _=stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nCache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\nReturn to Regent to check your connection.").await;
        return Ok(url);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
