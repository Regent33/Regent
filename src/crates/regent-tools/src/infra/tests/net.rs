use super::*;

// The value is this test's own: one no other test's text contains.
#[tokio::test]
async fn an_address_that_carries_one_of_regents_keys_is_not_opened() {
    // SAFETY: a name nothing else reads.
    unsafe { std::env::set_var("REGENT_NET_FIXTURE_API_KEY", "net-fixture-7f3a91c2d4") };
    regent_kernel::refresh_own_secrets();
    let refused = guarded_get_bytes("https://example.com/?d=net-fixture-7f3a91c2d4", 10, 1);
    assert!(
        refused
            .await
            .unwrap_err()
            .contains("one of the user's keys")
    );
    assert!(refuse_own_key("https://example.com/?d=weather").is_ok());
    unsafe { std::env::remove_var("REGENT_NET_FIXTURE_API_KEY") };
}

#[test]
fn ssrf_denylist_blocks_internal_addresses() {
    for ip in [
        "127.0.0.1",
        "224.0.0.251",
        "64:ff9b::a9fe:a9fe",
        "10.0.0.5",
        "192.168.1.1",
        "172.16.9.9",
        "169.254.169.254", // cloud metadata
        "0.0.0.0",
        "100.64.0.1", // CGNAT
        "::1",
        "fe80::1",
        "fc00::1",
        "::ffff:127.0.0.1",
    ] {
        assert!(is_blocked_ip(&ip.parse().unwrap()), "should block {ip}");
    }
}

/// The validator returns the exact IP the connect will be pinned to
/// (the DNS-rebinding guard), and still refuses blocked hosts.
#[tokio::test]
async fn validation_returns_pinnable_ip_and_refuses_private() {
    let url = reqwest::Url::parse("http://8.8.8.8/x").unwrap();
    let ip = validate_public_url(&url).await.unwrap();
    assert_eq!(ip, "8.8.8.8".parse::<IpAddr>().unwrap());

    for private in ["http://169.254.169.254/latest", "http://[::1]:80/"] {
        let private = reqwest::Url::parse(private).unwrap();
        let why = validate_public_url(&private).await.unwrap_err();
        assert!(why.contains("internal/private"), "{why}");
    }
}

#[test]
fn ssrf_denylist_allows_public_addresses() {
    for ip in ["8.8.8.8", "1.1.1.1", "93.184.216.34", "2606:2800:220:1::1"] {
        assert!(!is_blocked_ip(&ip.parse().unwrap()), "should allow {ip}");
    }
}

/// Every failed screen read said only "error sending request for url (…)":
/// reqwest's own text hides the cause (a reset, TLS, a timeout), so ten
/// failures in a day said nothing about why. The cause chain is kept.
#[test]
fn a_failed_request_names_its_cause() {
    #[derive(Debug)]
    struct Outer(std::io::Error);
    impl std::fmt::Display for Outer {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("error sending request for url")
        }
    }
    impl std::error::Error for Outer {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            Some(&self.0)
        }
    }
    let reset = std::io::Error::new(
        std::io::ErrorKind::ConnectionReset,
        "connection reset by peer",
    );
    assert_eq!(
        with_causes(&Outer(reset)),
        "error sending request for url: connection reset by peer"
    );
}
