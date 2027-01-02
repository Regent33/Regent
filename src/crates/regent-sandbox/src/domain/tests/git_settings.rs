use super::*;

const FRESH: &str = "[core]\n\trepositoryformatversion = 0\n\tfilemode = false\n\tbare = false\n\tlogallrefupdates = true\n\tsymlinks = false\n\tignorecase = true\n";

#[test]
fn what_git_itself_writes_is_harmless() {
    let more = "[user]\n\tname = A Person\n\temail = a@b.invalid\n[remote \"origin\"]\n\turl = https://github.com/a/b.git\n\tfetch = +refs/heads/*:refs/remotes/origin/*\n[branch \"main\"]\n\tremote = origin\n\tmerge = refs/heads/main\n";
    assert_eq!(harmless(FRESH, ""), Ok(()));
    assert_eq!(harmless(&format!("{FRESH}{more}"), FRESH), Ok(()));
    for url in [
        "git@github.com:a/b.git",
        "ssh://git@host:22/a/b",
        "http://host:8080/a",
    ] {
        let text = format!("[remote \"o\"]\n\turl = {url}\n");
        assert_eq!(harmless(&text, ""), Ok(()), "{url}");
    }
}

#[test]
fn what_can_start_a_program_is_not() {
    for bad in [
        "[core]\n\tfsmonitor = ./x",
        "[core]\n\tfsmonitor",
        "[core]\n\tsshCommand = x",
        "[core]\n\thooksPath = h",
        "[core]\n\tpager = x",
        "[core]\n\teditor = x",
        "[core]\n\tattributesFile = x",
        "[core]\n\tworktree = /",
        "[core]\n\tbare = true",
        "[CORE]\n\tSSHCOMMAND = x",
        "[core] sshCommand = x",
        "[include]\n\tpath = x",
        "[includeIf \"gitdir:/\"]\n\tpath = x",
        "[alias]\n\tstatus = !x",
        "[filter \"a\"]\n\tclean = x",
        "[diff \"a\"]\n\ttextconv = x",
        "[credential]\n\thelper = !x",
        "[credential \"https://a\"]\n\thelper = !x",
        "[url \"ext::x\"]\n\tinsteadOf = https://",
        "[remote \"o\"]\n\tuploadpack = x",
        "[remote \"o\"]\n\tpromisor = true",
        "[remote \"o\"]\n\turl = ext::sh -c x",
        "[remote \"o\"]\n\turl = /tmp/other.git",
        "[remote \"o\"]\n\turl = ../other.git",
        "[remote \"o\"]\n\turl = ssh://-oProxyCommand=x/a",
        "[remote \"o\"]\n\turl = x@-oProxyCommand=y:a",
        "[branch \"m\"]\n\tremote = ext::sh",
        "[extensions]\n\tworktreeConfig = true",
        "[gpg]\n\tprogram = x",
        "[commit]\n\tgpgsign = true",
        // Two lines that git reads as one.
        "[user]\n\tname = a \\\n\tb\n",
        "[user \"a\\\"]\n\tname = b",
        "key = before any section",
    ] {
        assert!(harmless(bad, "").is_err(), "{bad}");
    }
}

/// `npx husky` in a new project: the repository stays, and starts nothing.
#[test]
fn only_what_is_harmless_is_left() {
    let text = format!("{FRESH}\thooksPath = .husky/_\n[user]\n\tname = b\n[alias]\n\tst = !x\n");
    let (kept, gone) = only_harmless(&text);
    assert_eq!(harmless(&kept, ""), Ok(()));
    assert!(
        kept.contains("name = b") && kept.contains("ignorecase = true"),
        "{kept}"
    );
    assert!(!kept.contains("husky") && !kept.contains("!x"), "{kept}");
    assert_eq!(
        gone,
        ["the setting `core.hookspath`", "the setting `alias.st`"]
    );
}

#[test]
fn what_the_owner_set_stays_and_nothing_is_added_to_it() {
    let theirs = format!("{FRESH}[core]\n\tsshCommand = theirs\n");
    let named = format!("{theirs}[user]\n\tname = b\n");
    assert_eq!(harmless(&named, &theirs), Ok(()));
    assert!(harmless(FRESH, &theirs).is_err(), "gone");
    let other = named.replace("theirs", "evil");
    assert!(harmless(&other, &theirs).is_err());
}
