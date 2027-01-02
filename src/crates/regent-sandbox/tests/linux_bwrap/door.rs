use super::support::*;
use std::time::Duration;

/// It has a network of its own, and `try_page` opens its page from outside.
#[tokio::test]
#[ignore = "live: needs bubblewrap, curl and python3 (CI: sandbox-linux)"]
async fn a_server_it_starts_can_be_lent_to_a_browser_outside() {
    let (f, p) = (fixture(), proxy().await);
    let free = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = free.local_addr().unwrap().port();
    drop(free);
    let page = || {
        let at = format!("http://127.0.0.1:{port}/page.txt");
        let asked = ["-s", "--noproxy", "*", &at, &at, &at, "--parallel"];
        let asked = std::process::Command::new("curl").args(asked).output();
        text(&asked.unwrap().stdout)
    };
    let sb = sandbox(&f, &p);
    for host in ["127.0.0.1", "::1"] {
        let cmd = format!(
            "sleep 1; echo mine > page.txt; exec python3 -m http.server {port} --bind {host}"
        );
        let mut server = Box::pin(regent_sandbox::serving(port, run(&sb, &f, &cmd)));
        let short = Duration::from_millis(700);
        assert!(tokio::time::timeout(short, &mut server).await.is_err());
        assert_eq!(page(), "", "it was open before the server was up");
        let mut got = String::new();
        for _ in 0..40 {
            let step = tokio::time::timeout(Duration::from_millis(200), &mut server).await;
            assert!(step.is_err(), "the server ended: {step:?}");
            got = page();
            if !got.is_empty() {
                break;
            }
        }
        assert_eq!(got, "mine\nmine\nmine\n", "{host}");
        drop(server);
        assert!(until(Duration::from_secs(3), || page().is_empty()).await);
    }
}
