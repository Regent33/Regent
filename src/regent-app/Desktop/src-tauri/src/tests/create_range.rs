//! Byte ranges on the `regent-create` scheme: a clip is seeked and read in
//! pieces, never whole, and a range it cannot satisfy is a 416.

use super::range;
use crate::create_scheme::respond_range;
use std::path::Path;

fn home(clip: &[u8]) -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("artifacts/create/alpha/assets");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        home.path().join("artifacts/create/alpha/index.html"),
        "<p>x</p>",
    )
    .unwrap();
    std::fs::write(dir.join("clip.mp4"), clip).unwrap();
    home
}

fn get(home: &Path, range: Option<&str>) -> (u16, Option<String>, Vec<u8>) {
    let r = respond_range(
        home,
        "GET",
        "http://regent-create.localhost/alpha/assets/clip.mp4",
        range,
    );
    let header = r
        .headers()
        .get("content-range")
        .map(|v| v.to_str().unwrap().to_owned());
    assert_eq!(r.headers()["accept-ranges"], "bytes");
    (r.status().as_u16(), header, r.body().clone())
}

#[test]
fn a_range_request_gets_206_and_only_those_bytes() {
    let h = home(b"0123456789");
    let (status, range, body) = get(h.path(), Some("bytes=2-5"));
    assert_eq!((status, range.as_deref()), (206, Some("bytes 2-5/10")));
    assert_eq!(body, b"2345");
    // Open-ended, and past the end, both stop at the last byte.
    assert_eq!(get(h.path(), Some("bytes=7-")).2, b"789");
    assert_eq!(get(h.path(), Some("bytes=8-99")).2, b"89");
    // No range: the whole file, still saying ranges work.
    assert_eq!(get(h.path(), None), (200, None, b"0123456789".to_vec()));
    // Several ranges: the first one is served.
    assert_eq!(get(h.path(), Some("bytes=0-1, 4-5")).2, b"01");
}

#[test]
fn a_suffix_range_reads_the_tail() {
    let h = home(b"0123456789");
    let (status, range, body) = get(h.path(), Some("bytes=-3"));
    assert_eq!((status, range.as_deref()), (206, Some("bytes 7-9/10")));
    assert_eq!(body, b"789");
    assert_eq!(get(h.path(), Some("bytes=-50")).2, b"0123456789");
}

#[test]
fn a_range_past_the_end_gets_416() {
    let h = home(b"0123456789");
    for bad in ["bytes=10-", "bytes=10-12", "bytes=-0"] {
        let (status, range, body) = get(h.path(), Some(bad));
        assert_eq!(
            (status, range.as_deref()),
            (416, Some("bytes */10")),
            "{bad}"
        );
        assert!(body.is_empty());
    }
    // A header that isn't a byte range is ignored, as HTTP says.
    for odd in [
        "items=0-1",
        "bytes=a-b",
        "bytes=",
        "bytes=5-2",
        "bytes=+1-2",
    ] {
        assert_eq!(range(odd, 10), Ok(None), "{odd}");
    }
    assert_eq!(range("bytes=0-0", 0), Err(super::Unsatisfiable));
}

#[test]
fn a_big_clip_is_never_read_whole() {
    let h = home(b"");
    let clip = h.path().join("artifacts/create/alpha/assets/clip.mp4");
    // 4 GB on paper: reading it whole would take seconds and gigabytes.
    std::fs::File::create(&clip)
        .unwrap()
        .set_len(4 << 30)
        .unwrap();
    let started = std::time::Instant::now();
    let (status, range, body) = get(h.path(), Some("bytes=1000-1099"));
    assert_eq!(status, 206);
    assert_eq!(range.as_deref(), Some("bytes 1000-1099/4294967296"));
    assert_eq!(body.len(), 100);
    assert!(started.elapsed().as_secs() < 2, "{:?}", started.elapsed());
    // An open-ended ask is answered in pieces too.
    let (_, range, body) = get(h.path(), Some("bytes=0-"));
    assert_eq!(body.len() as u64, super::MAX_PIECE);
    assert_eq!(range.as_deref(), Some("bytes 0-8388607/4294967296"));
}

#[test]
fn head_uses_metadata_and_large_gets_are_bounded_even_with_bad_ranges() {
    let h = home(b"");
    let clip = h.path().join("artifacts/create/alpha/assets/clip.mp4");
    std::fs::File::create(&clip)
        .unwrap()
        .set_len(9 << 20)
        .unwrap();
    let uri = "http://regent-create.localhost/alpha/assets/clip.mp4";
    let head = respond_range(h.path(), "HEAD", uri, Some("bytes=2-5"));
    assert!(head.body().is_empty());
    assert_eq!(head.status(), 200);
    assert_eq!(head.headers()["content-length"], "9437184");
    for asked in [None, Some("bytes=oops")] {
        let (status, header, body) = get(h.path(), asked);
        assert_eq!(status, 206);
        assert_eq!(header.as_deref(), Some("bytes 0-8388607/9437184"));
        assert_eq!(body.len(), 8 << 20);
    }
}

#[test]
fn a_large_suffix_returns_the_end_and_range_math_cannot_overflow() {
    assert_eq!(
        range("Bytes=-9437184", 10 << 20),
        Ok(Some((2 << 20, (10 << 20) - 1)))
    );
    assert_eq!(
        range("bytes=18446744073709551613-", u64::MAX),
        Ok(Some((u64::MAX - 2, u64::MAX - 1)))
    );
    assert_eq!(range("bytes=5-2", 10), Ok(None));
}
