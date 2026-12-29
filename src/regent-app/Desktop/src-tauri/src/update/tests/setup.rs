//! The download and the check, against a stand-in for GitHub on this computer.

use super::{download, open, Limits, Setup};
use crate::update::Problem;
use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256};
use std::future::pending;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::Url;

#[path = "github.rs"]
mod github;
use github::{github, ok, sent_on, sums, Asked, GONE, NAME, QUIET};

const LIMITS: Limits = Limits {
    bytes: 100_000,
    silence: Duration::from_secs(20),
};

/// A download into a folder of its own; the folder too, to look at afterwards.
async fn get(
    address: &Url,
    limits: Limits,
) -> (Result<Setup, Problem>, PathBuf, tempfile::TempDir) {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("setup");
    let got = download(address, NAME, &dir, limits, &[], pending(), |_| {}).await;
    (got, dir, home)
}

/// It failed with `problem`, and nothing of the file is left.
async fn fails(answers: impl Fn(&str, u16) -> Vec<u8> + Send + 'static, problem: Problem) -> Asked {
    let (address, asked) = github(answers);
    let (got, dir, _home) = get(&address, LIMITS).await;
    assert_eq!(got.unwrap_err(), problem);
    assert!(!dir.exists(), "the partial or wrong file is gone");
    asked
}

#[tokio::test]
async fn a_good_file_is_saved_and_its_progress_told() {
    let body = vec![7u8; 90_000];
    let sent = body.clone();
    let (address, _) = github(move |path, _| match path {
        p if p.ends_with(".sha256") => sums(&sent),
        "/files/1" => ok(&sent),
        _ => sent_on("/files/1"),
    });
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("setup");
    // What an earlier download left behind goes first.
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("old.exe"), "old").unwrap();
    let told = Mutex::new(Vec::new());
    let tell = |percent| told.lock().unwrap().push(percent);
    let setup = download(&address, NAME, &dir, LIMITS, &[], pending(), tell)
        .await
        .unwrap();
    assert_eq!(setup.path, dir.join(NAME));
    assert_eq!(std::fs::read(&setup.path).unwrap(), body);
    assert!(!dir.join("old.exe").exists());
    let told = told.into_inner().unwrap();
    assert_eq!(told.last(), Some(&100));
    assert!(told.windows(2).all(|two| two[0] < two[1]), "{told:?}");
}

/// The same files, with the key `by` built in and `signature` beside the sums.
async fn signed_with(signature: Option<String>, name: &str) -> Result<Setup, Problem> {
    let own = SigningKey::from_bytes(&[7; 32]);
    let (address, _) = github(move |path, _| match path {
        p if p.ends_with(".sha256") => sums(b"setup"),
        p if p.ends_with(".sig") => signature
            .as_ref()
            .map_or(GONE.to_vec(), |s| ok(s.as_bytes())),
        _ => ok(b"setup"),
    });
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("setup");
    let by = [own.verifying_key()];
    download(&address, name, &dir, LIMITS, &by, pending(), |_| {}).await
}

#[tokio::test]
async fn once_a_key_is_built_in_only_a_signed_checksum_counts() {
    let sums = format!(
        "{:x}  Regent Setup_0.3.0_x64-setup.exe\r\n",
        Sha256::digest(b"setup")
    );
    let by = |seed: u8| {
        let signature = SigningKey::from_bytes(&[seed; 32]).sign(sums.as_bytes());
        Some(format!("{signature:x}\n"))
    };
    assert!(signed_with(by(7), NAME).await.is_ok());
    let refused = [
        signed_with(by(8), NAME).await,
        signed_with(None, NAME).await,
        // Signed, but the checksum of another version.
        signed_with(by(7), "Regent.Setup_0.4.0_x64-setup.exe").await,
    ];
    for answer in refused {
        assert_eq!(answer.unwrap_err(), Problem::Mismatch);
    }
}

#[tokio::test]
async fn a_wrong_hash_is_refused() {
    let answers = |path: &str, _| {
        if path.ends_with(".sha256") {
            sums(b"the real one")
        } else {
            ok(b"another one")
        }
    };
    fails(answers, Problem::Mismatch).await;
}

#[tokio::test]
async fn a_file_that_is_too_large_is_refused_whether_or_not_it_says_so() {
    let big = vec![1u8; 100_001];
    let says_so = big.clone();
    fails(
        move |path, _| {
            if path.ends_with(".sha256") {
                sums(&says_so)
            } else {
                ok(&says_so)
            }
        },
        Problem::Mismatch,
    )
    .await;
    let silent = [b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n", &big[..]].concat();
    fails(
        move |path, _| {
            if path.ends_with(".sha256") {
                sums(&big)
            } else {
                silent.clone()
            }
        },
        Problem::Mismatch,
    )
    .await;
}

#[tokio::test]
async fn a_download_that_is_cut_off_is_refused() {
    let answers = |path: &str, _| match path {
        p if p.ends_with(".sha256") => sums(b"0123456789"),
        _ => b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\n0123".to_vec(),
    };
    fails(answers, Problem::Network).await;
}

#[tokio::test]
async fn a_download_that_goes_quiet_is_given_up() {
    let (address, _) = github(|path, _| match path {
        p if p.ends_with(".sha256") => sums(b"0123456789"),
        _ => [b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\n0123", QUIET].concat(),
    });
    let limits = Limits {
        silence: Duration::from_millis(1500),
        ..LIMITS
    };
    let (got, dir, _home) = get(&address, limits).await;
    assert_eq!(got.unwrap_err(), Problem::Network);
    assert!(!dir.exists());
}

#[tokio::test]
async fn a_redirect_to_a_foreign_host_is_refused_before_it_is_asked() {
    // "localhost" is another host than "127.0.0.1" here, and would answer.
    let answers = |path: &str, port| match path {
        p if p.ends_with(".sha256") => sums(b"x"),
        "/foreign" => ok(b"x"),
        _ => sent_on(&format!("http://localhost:{port}/foreign")),
    };
    let asked = fails(answers, Problem::Redirect).await;
    assert!(!asked.lock().unwrap().iter().any(|path| path == "/foreign"));
}

#[tokio::test]
async fn redirects_that_never_end_are_given_up() {
    fails(|path, _| sent_on(path), Problem::Network).await;
}

#[tokio::test]
async fn no_checksum_means_the_file_is_not_even_asked_for() {
    let asked = fails(
        |path, _| {
            if path.ends_with(".sha256") {
                GONE.to_vec()
            } else {
                ok(b"x")
            }
        },
        Problem::NoSetup,
    )
    .await;
    assert_eq!(asked.lock().unwrap().len(), 1);
    // A page where the hash should be is no hash.
    fails(|_, _| ok(b"<!doctype html>"), Problem::NoSetup).await;
}

#[tokio::test]
async fn a_release_without_a_setup_says_so() {
    let answers = |path: &str, _| {
        if path.ends_with(".sha256") {
            sums(b"x")
        } else {
            GONE.to_vec()
        }
    };
    fails(answers, Problem::NoSetup).await;
}

#[tokio::test]
async fn cancel_stops_it_and_removes_the_partial_file() {
    let (address, _) = github(|path, _| match path {
        p if p.ends_with(".sha256") => sums(b"0123456789"),
        _ => [b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\n0123", QUIET].concat(),
    });
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("setup");
    let (tell, told) = tokio::sync::oneshot::channel();
    let tell = Mutex::new(Some(tell));
    // Cancelled once the first piece is on the disk.
    let first_piece = |_| {
        if let Some(tell) = tell.lock().unwrap().take() {
            let _ = tell.send(());
        }
    };
    let stop = async {
        let _ = told.await;
    };
    let got = download(&address, NAME, &dir, LIMITS, &[], stop, first_piece).await;
    assert_eq!(got.unwrap_err(), Problem::Cancelled);
    assert!(!dir.exists());
}

/// A checked Setup file on the disk.
fn saved(home: &Path) -> Setup {
    let path = home.join(NAME);
    std::fs::write(&path, "the real one").unwrap();
    let sha256 = format!("{:x}", Sha256::digest(b"the real one"));
    Setup { path, sha256 }
}

#[test]
fn a_checked_file_is_opened_and_cannot_change_while_it_starts() {
    let home = tempfile::tempdir().unwrap();
    let setup = saved(home.path());
    let mut started = None;
    open(&setup, |path| {
        started = Some(path.to_owned());
        #[cfg(windows)]
        assert!(std::fs::write(path, "swapped").is_err() && std::fs::remove_file(path).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700, "it can be run, by this person only");
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(started, Some(setup.path));
}

#[test]
fn a_file_swapped_after_the_check_is_never_opened() {
    let home = tempfile::tempdir().unwrap();
    let setup = saved(home.path());
    std::fs::write(&setup.path, "another one").unwrap();
    let start = |_: &Path| -> std::io::Result<()> { panic!("opened a file that is not checked") };
    assert_eq!(open(&setup, start).unwrap_err(), Problem::Mismatch);
    std::fs::remove_file(&setup.path).unwrap();
    assert_eq!(open(&setup, start).unwrap_err(), Problem::Mismatch, "gone");
}

#[test]
fn a_setup_that_does_not_start_says_so() {
    let home = tempfile::tempdir().unwrap();
    let start = |_: &Path| Err(std::io::ErrorKind::PermissionDenied.into());
    assert_eq!(open(&saved(home.path()), start).unwrap_err(), Problem::Open);
}
