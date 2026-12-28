use super::*;

fn list(entries: &[&str]) -> Allowlist {
    Allowlist::new(entries)
}

#[test]
fn an_empty_list_allows_nothing() {
    let none = list(&[]);
    for host in ["example.com", "127.0.0.1", "localhost", "::1"] {
        assert!(!none.allows(host), "{host}");
    }
}

#[test]
fn a_plain_entry_matches_that_host_only() {
    let a = list(&["example.com"]);
    assert!(a.allows("example.com"));
    assert!(a.allows("EXAMPLE.com"), "case folds");
    assert!(
        a.allows("example.com."),
        "a trailing root dot is the same host"
    );
    assert!(!a.allows("sub.example.com"));
    assert!(!a.allows("badexample.com"));
    assert!(!a.allows("example.com.evil.test"));
}

#[test]
fn a_dotted_entry_matches_subdomains_only() {
    for entry in [".example.com", "*.example.com"] {
        let a = list(&[entry]);
        assert!(a.allows("api.example.com"), "{entry}");
        assert!(a.allows("a.b.example.com"), "{entry}");
        assert!(
            !a.allows("example.com"),
            "{entry}: the apex is not a subdomain"
        );
        assert!(!a.allows("badexample.com"), "{entry}");
        assert!(!a.allows("api.example.com.evil.test"), "{entry}");
    }
}

#[test]
fn ip_literals_need_their_own_entry() {
    let domains = list(&["example.com", ".example.com", "localhost"]);
    for ip in [
        "127.0.0.1",
        "93.184.216.34",
        "::1",
        "[::1]",
        "2130706433",
        "0x7f.1",
    ] {
        assert!(!domains.allows(ip), "{ip}");
    }
    let listed = list(&["127.0.0.1", "[::1]"]);
    assert!(listed.allows("127.0.0.1"));
    assert!(listed.allows("::1"));
    assert!(listed.allows("[::1]"));
    assert!(!listed.allows("127.0.0.2"));
    assert!(
        !listed.allows("localhost"),
        "a listed IP does not allow a name"
    );
}

#[test]
fn an_ipv4_mapped_ipv6_literal_is_the_ipv4_entry() {
    let a = list(&["10.0.0.5"]);
    assert!(a.allows("::ffff:10.0.0.5"));
    assert!(!a.allows("::ffff:10.0.0.6"));
}

#[test]
fn malformed_hosts_never_match() {
    let a = list(&["example.com", ".example.com"]);
    for host in [
        "",
        ".",
        "..",
        ".example.com",
        "a..example.com",
        "exa mple.com",
        "example.com:443",
        "a@example.com",
        "ex\u{0}ample.com",
        "bücher.example.com",
    ] {
        assert!(!a.allows(host), "{host:?}");
    }
    assert!(!is_valid_host(&"a".repeat(64)), "label over 63 bytes");
    assert!(is_valid_host("xn--bcher-kva.example"));
}

#[test]
fn normalizing_is_stable() {
    assert_eq!(normalize_host("[::1]"), "::1");
    assert_eq!(normalize_host("Example.COM."), "example.com");
}

/// Sandbox critic I8: which resolved addresses the proxy may connect to when
/// only a name is listed.
#[test]
fn only_public_addresses_count_as_public() {
    for private in [
        "127.0.0.1",
        "127.9.9.9",
        "10.1.2.3",
        "172.16.0.1",
        "192.168.1.1",
        "169.254.169.254",
        "100.64.0.1",
        "0.0.0.0",
        "255.255.255.255",
        "224.0.0.1",
        "::1",
        "::",
        "fc00::1",
        "fd12:3456::1",
        "fe80::1",
        "::ffff:127.0.0.1",
        "::ffff:10.0.0.1",
        // Sandbox critic r2 M6: NAT64 (the well-known /96 and the local-use
        // /48) and 6to4 carry an IPv4 address, private ones included.
        "64:ff9b::7f00:1",
        "64:ff9b::a00:1",
        "64:ff9b:1::c0a8:101",
        "64:ff9b::808:808",
        "2002:7f00:1::1",
        "2002:c0a8:101::1",
        "2002:808:808::1",
    ] {
        assert!(!is_public(private.parse().unwrap()), "{private}");
    }
    for public in [
        "93.184.216.34",
        "1.1.1.1",
        "2606:4700::1111",
        "::ffff:8.8.8.8",
    ] {
        assert!(is_public(public.parse().unwrap()), "{public}");
    }
}

#[test]
fn a_listed_address_is_known_in_any_spelling() {
    let l = list(&["127.0.0.1", "example.com"]);
    assert!(l.lists_ip("127.0.0.1".parse().unwrap()));
    assert!(l.lists_ip("::ffff:127.0.0.1".parse().unwrap()));
    assert!(!l.lists_ip("::1".parse().unwrap()));
}
