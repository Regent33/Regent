//! Unit tests for `ps_quote` (file-size rule; same module tree via #[path]).
use super::*;

#[test]
fn every_powershell_quote_is_doubled() {
    assert_eq!(ps_quote("plain"), "'plain'");
    assert_eq!(ps_quote("it's"), "'it''s'");
    assert_eq!(
        ps_quote("x\u{2019}; calc; \u{2019}"),
        "'x\u{2019}\u{2019}; calc; \u{2019}\u{2019}'"
    );
    assert_eq!(
        ps_quote("\u{2018}\u{201A}\u{201B}"),
        "'\u{2018}\u{2018}\u{201A}\u{201A}\u{201B}\u{201B}'"
    );
}

/// The real interpreter: a curly quote must not end the literal and run
/// what follows (it did before this helper existed).
#[cfg(windows)]
#[tokio::test]
async fn a_quoted_literal_round_trips_through_powershell() {
    let text = "x\u{2019}; Write-Output INJECTED; \u{2018}'\u{201A}\u{201B}";
    let script = format!(
        "[Console]::OutputEncoding=[Text.Encoding]::UTF8; Write-Output {}",
        ps_quote(text)
    );
    let out = super::super::powershell::run_ps(&script).await.unwrap();
    assert_eq!(out.trim_end(), text);
}
