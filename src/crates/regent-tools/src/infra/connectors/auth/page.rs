//! The page a browser shows when somebody comes back from signing in. It says
//! how it went, so it is sent only once Regent knows. Everything is in the one
//! answer: nothing is fetched, and nobody listens there afterwards.

use super::words::words;
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;

const PAGE: &str = include_str!("page/page.html");
// Made by scripts/tools/sign-in-page/art.ts from the App's own portrait.
const DAY: &str = include_str!("page/day.svg");
const NIGHT: &str = include_str!("page/night.svg");
const CHORUS: &[u8] =
    include_bytes!("../../../../../../regent-app/Desktop/public/fonts/CHORUS-BLACK.otf");
const ARCHIVO: &[u8] =
    include_bytes!("../../../../../../regent-app/Desktop/public/fonts/Archivo-latin.woff2");
/// The address holds the one-time code: people copy it and share their screen.
const SCRIPT: &str = "history.replaceState(null,'','/')";

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome<'a> {
    /// Signed in with ChatGPT.
    Plan,
    /// Signed in to the service of the connector with this name.
    Service(&'a str),
    Failed,
}

/// The browser that came back. It waits for its page.
pub struct Browser {
    pub(super) stream: TcpStream,
    /// Its `Accept-Language`.
    pub(super) asked: String,
}

impl Browser {
    pub async fn show(mut self, outcome: Outcome<'_>) {
        let answer = answer(&self.asked, &outcome);
        self.stream.write_all(answer.as_bytes()).await.ok();
        self.stream.shutdown().await.ok();
    }
}

/// A connector's name as a person writes it. They may have named it themselves,
/// so nothing in it may act as part of the page.
fn named(outcome: &Outcome) -> String {
    let Outcome::Service(name) = outcome else {
        return String::new();
    };
    let mut letters = name.chars().take(40);
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first
        .chain(letters)
        .map(|c| match c {
            '-' | '_' | '<' | '>' | '&' | '"' | '{' | '}' => ' ',
            c => c,
        })
        .collect()
}

fn answer(asked: &str, outcome: &Outcome) -> String {
    let (lang, title, text) = words(asked, outcome);
    let mut state = match outcome {
        Outcome::Failed => "failed".to_owned(),
        _ => "done".to_owned(),
    };
    if title.chars().count() > 12 {
        state += " long";
    }
    let page = PAGE
        .replace("{lang}", lang)
        .replace("{state}", &state)
        .replace("{title}", title)
        .replace("{text}", &text.replace("{name}", &named(outcome)))
        .replace("{script}", SCRIPT)
        .replace("{day}", DAY.trim())
        .replace("{night}", NIGHT.trim())
        .replace("{chorus}", &B64.encode(CHORUS))
        .replace("{archivo}", &B64.encode(ARCHIVO));
    let script = B64.encode(Sha256::digest(SCRIPT));
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\
         Content-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; font-src data:; \
         img-src data:; script-src 'sha256-{script}'; frame-ancestors 'none'\r\n\
         X-Content-Type-Options: nosniff\r\nCache-Control: no-store\r\n\
         Referrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{page}",
        page.len()
    )
}

#[cfg(test)]
#[path = "tests/page.rs"]
mod tests;
