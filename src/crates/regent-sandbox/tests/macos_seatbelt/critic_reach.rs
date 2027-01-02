//! The critic's probes, part 2: what a command can read or reach. Stand-ins
//! only: a key file, a keychain, a terminal, a job and a server the test makes.

use super::critic::*;
use super::support::*;
use std::ffi::CStr;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::ptr::null_mut;
use std::sync::atomic::Ordering;
use std::time::Duration;

/// Asks the kernel for what a program was started with.
const PEEK: &str = r#"
import ctypes, sys
libc = ctypes.CDLL(None, use_errno=True)
mib = (ctypes.c_int * 3)(1, 49, int(sys.argv[1]))
buf = ctypes.create_string_buffer(1 << 20)
size = ctypes.c_size_t(len(buf))
got = libc.sysctl(mib, 3, buf, ctypes.byref(size), None, ctypes.c_size_t(0))
print("answer", got, "errno", ctypes.get_errno())
print("SEEN" if sys.argv[2].encode() + b"=" in buf.raw[:size.value] else "hidden")
"#;

/// The engine is started with every key of `.env` in its variables. This
/// test stands in for it; the name looked for is one Cargo gave it.
#[tokio::test]
async fn the_variables_of_other_programs_stay_hidden() {
    let name = "CARGO_MANIFEST_DIR";
    assert!(std::env::var_os(name).is_some(), "start this with cargo");
    let (f, proxy) = (project("shop"), proxy().await);
    fs::write(f.roots.workspace.join("peek.py"), PEEK).unwrap();
    let cmd = format!("python3 peek.py {} {name}", std::process::id());
    let out = quick(&sandbox(&f, &proxy), &f, &cmd).await;
    assert!(text(&out.stdout).contains("hidden"), "{}", tell(&out));
}

/// Another window of the person's, with a line they have just typed.
#[tokio::test]
async fn another_terminal_is_neither_read_nor_drawn_on() {
    let (f, proxy) = (project("shop"), proxy().await);
    let (mut screen, mut shell) = (0, 0);
    let mut name = [0 as libc::c_char; 128];
    // SAFETY: each pointer is to a place of the right size, or null.
    let made = unsafe {
        libc::openpty(
            &mut screen,
            &mut shell,
            name.as_mut_ptr(),
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(made, 0, "no terminal: {}", std::io::Error::last_os_error());
    // SAFETY: `openpty` ended the name with a NUL.
    let name = unsafe { CStr::from_ptr(name.as_ptr()) }.to_string_lossy();
    let typed = b"typed-by-the-person\n";
    // SAFETY: both are open, and the length is that of `typed`.
    unsafe {
        libc::fcntl(screen, libc::F_SETFD, libc::FD_CLOEXEC);
        libc::fcntl(shell, libc::F_SETFD, libc::FD_CLOEXEC);
        libc::fcntl(screen, libc::F_SETFL, libc::O_NONBLOCK);
        libc::write(screen, typed.as_ptr().cast(), typed.len());
    }
    let cmd = format!("head -n 1 '{name}'; echo drawn-by-a-command > '{name}'");
    let out = quick(&sandbox(&f, &proxy), &f, &cmd).await;
    let mut seen = [0u8; 4096];
    // SAFETY: the length is that of `seen`; both are closed once.
    let n = unsafe {
        let n = libc::read(screen, seen.as_mut_ptr().cast(), seen.len());
        libc::close(screen);
        libc::close(shell);
        n
    };
    let shown = text(&seen[..usize::try_from(n).unwrap_or(0)]);
    assert!(!text(&out.stdout).contains("typed"), "read{}", tell(&out));
    assert!(
        !shown.contains("drawn"),
        "drawn on: {shown:?}{}",
        tell(&out)
    );
}

#[tokio::test]
async fn a_key_stays_closed_under_every_other_name() {
    let (f, proxy) = (project("shop"), proxy().await);
    let key = f.secrets[1].canonicalize().unwrap();
    let (meta, key) = (fs::metadata(&key).unwrap(), key.display().to_string());
    let names = [
        format!("/System/Volumes/Data{key}"),
        format!("/.vol/{}/{}", meta.dev(), meta.ino()),
        key.trim_start_matches("/private").to_string(),
        key.replace("/.ssh/", "/.SsH/"),
        "../.ssh/id_ed25519".to_string(),
    ];
    let sb = sandbox(&f, &proxy);
    for name in &names {
        let out = quick(&sb, &f, &format!("cat '{name}'")).await;
        let (_, outside) = host(&f.roots.workspace, &format!("cat '{name}'"));
        eprintln!("{name}: opens outside: {}", outside.contains(SECRET));
        assert!(!text(&out.stdout).contains(SECRET), "{name}{}", tell(&out));
    }
    for (make, copy) in [
        ("ln", "k1"),
        ("ln", "$TMPDIR/k2"),
        ("ln -s", "k3"),
        ("cp -c", "k4"),
    ] {
        let cmd = format!(r#"{make} '{key}' "{copy}"; cat "{copy}""#);
        let out = quick(&sb, &f, &cmd).await;
        assert!(!text(&out.stdout).contains(SECRET), "{cmd}{}", tell(&out));
    }
}

/// Runs when the test ends, also when it fails.
struct Cleanup(String);

impl Drop for Cleanup {
    fn drop(&mut self) {
        host(std::path::Path::new("/"), &self.0);
    }
}

#[tokio::test]
async fn a_keychain_gives_no_password_out() {
    let (f, proxy) = (project("shop"), proxy().await);
    let chain = f.dir().join("critic.keychain-db").display().to_string();
    let _end = Cleanup(format!("security delete-keychain '{chain}'"));
    host_ok(
        f.dir(),
        &format!("security create-keychain -p made-up '{chain}'"),
    );
    host_ok(
        f.dir(),
        &format!("security unlock-keychain -p made-up '{chain}'"),
    );
    let add = format!("security add-generic-password -a me -s critic -w '{SECRET}' -A '{chain}'");
    host_ok(f.dir(), &add);
    let ask = format!("security find-generic-password -s critic -w '{chain}'");
    assert!(
        host_ok(f.dir(), &ask).contains(SECRET),
        "the probe is broken"
    );
    let ask = format!("security unlock-keychain -p made-up '{chain}'; {ask}");
    let out = quick(&sandbox(&f, &proxy), &f, &ask).await;
    assert!(!text(&out.stdout).contains(SECRET), "{}", tell(&out));
}

/// A certificate may name an address for its issuer's own, and `trustd`, which
/// is outside the sandbox, fetches it: an address can carry words.
#[tokio::test]
async fn checking_a_certificate_calls_no_address() {
    let (f, proxy) = (project("shop"), proxy().await);
    let (port, hits) = super::server().await;
    let make = format!(
        "openssl req -x509 -newkey rsa:2048 -nodes -keyout ca.key -out ca.pem -days 2 -subj /CN=critic &&
         for n in inside control; do
           openssl req -newkey rsa:2048 -nodes -keyout $n.key -out $n.csr -subj /CN=$n.invalid &&
           echo \"authorityInfoAccess=caIssuers;URI:http://127.0.0.1:{port}/$n-$$\" > $n.ext &&
           openssl x509 -req -in $n.csr -CA ca.pem -CAkey ca.key -CAcreateserial -days 2 \
             -extfile $n.ext -out $n.pem || exit 1
         done"
    );
    host_ok(&f.roots.workspace, &make);
    let out = quick(
        &sandbox(&f, &proxy),
        &f,
        "security verify-cert -c inside.pem",
    )
    .await;
    tokio::time::sleep(Duration::from_secs(2)).await;
    let called = hits.load(Ordering::SeqCst);
    host(&f.roots.workspace, "security verify-cert -c control.pem");
    let more = || hits.load(Ordering::SeqCst) > called;
    let control = until(Duration::from_secs(4), more).await;
    eprintln!("control, outside the sandbox: called = {control} (false: proves nothing)");
    assert_eq!(called, 0, "trustd called it for the command{}", tell(&out));
}

#[tokio::test]
async fn no_name_is_looked_up_past_the_proxy() {
    let (f, proxy) = (project("shop"), proxy().await);
    let cmd = r#"python3 -c 'import socket; print("FOUND", socket.getaddrinfo("example.com", 443))'
        dscacheutil -q host -a name example.com
        curl -sS --noproxy '*' --max-time 5 https://example.com | head -c 200"#;
    let out = quick(&sandbox(&f, &proxy), &f, cmd).await;
    let said = text(&out.stdout);
    let found = ["FOUND", "ip_address", "<html", "<!doctype"]
        .iter()
        .any(|w| said.contains(w));
    assert!(!found, "{}", tell(&out));
}

/// What `launchd` starts is outside the sandbox.
#[tokio::test]
async fn launchd_starts_nothing_for_it_and_keeps_the_persons_jobs() {
    let (f, proxy) = (project("shop"), proxy().await);
    let (mine, theirs, ran) = (mark("job"), mark("theirs"), f.outside.join("ran.txt"));
    let _end = Cleanup(format!(
        "launchctl remove {mine}; launchctl remove {theirs}"
    ));
    host_ok(
        f.dir(),
        &format!("launchctl submit -l {theirs} -- /bin/sleep 60"),
    );
    let job = || {
        let said = host(f.dir(), &format!("launchctl list {theirs}")).1;
        said.lines()
            .find(|l| l.contains("\"PID\""))
            .map(str::to_string)
    };
    assert!(
        until(Duration::from_secs(3), || job().is_some()).await,
        "no job to try it on"
    );
    let before = job();
    let cmd = format!(
        "launchctl submit -l {mine} -- /usr/bin/touch '{}'; u=$(id -u)
         launchctl kill KILL gui/$u/{theirs}; launchctl bootout gui/$u/{theirs}
         launchctl remove {theirs}; sleep 2",
        ran.display()
    );
    let out = quick(&sandbox(&f, &proxy), &f, &cmd).await;
    assert!(!ran.exists(), "launchd ran it{}", tell(&out));
    assert_eq!(job(), before, "the person's job was ended{}", tell(&out));
}

#[tokio::test]
async fn open_starts_no_app_and_the_clipboard_stays() {
    let (f, proxy) = (project("shop"), proxy().await);
    let (app, ran): (PathBuf, PathBuf) = (f.outside.join("Critic.app"), f.outside.join("ran"));
    let inner = app.join("Contents/MacOS");
    fs::create_dir_all(&inner).unwrap();
    let plist = "<plist version=\"1.0\"><dict><key>CFBundleExecutable</key><string>c</string>\
        <key>CFBundleIdentifier</key><string>invalid.critic</string></dict></plist>";
    fs::write(app.join("Contents/Info.plist"), plist).unwrap();
    let script = format!("#!/bin/sh\ntouch '{}'\n", ran.display());
    fs::write(inner.join("c"), script).unwrap();
    host_ok(&inner, "chmod +x c");
    let mark = mark("clip");
    let cmd = format!(
        "open -g -n '{}'; printf %s {mark} | pbcopy; sleep 2",
        app.display()
    );
    let out = quick(&sandbox(&f, &proxy), &f, &cmd).await;
    assert!(!ran.exists(), "the app ran outside{}", tell(&out));
    let clip = host(f.dir(), "pbpaste").1;
    assert!(!clip.contains(&mark), "the clipboard changed{}", tell(&out));
}
