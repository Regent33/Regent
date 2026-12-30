//! Acceptance for Part C: one 10 s 3840x2160 / 60 fps transparent composition
//! becomes an H.264 MP4 and an alpha MOV, both checked with ffprobe, and
//! frames 0, 300 and 599 match what the browser shows at the same moments.
//!
//! Run by hand (minutes of rendering, GBs of ProRes in a temp folder):
//!   cargo test -p regent-media --test accept_4k -- --ignored --nocapture

use regent_media::application::render::render;
use regent_media::application::session::PageSession;
use regent_media::domain::export::{ExportFormat, VideoCodec};
use regent_media::infra::probe_run::sample_alpha;
use regent_media::{Composition, resolve_ffmpeg, resolve_ffprobe};
use std::path::{Path, PathBuf};

const FRAMES: [u32; 3] = [0, 300, 599];
/// Whole-frame mean, and the worst 16x16 block: a mean over 8.3 M mostly
/// transparent pixels can hide a misplaced bar, a block cannot.
const MP4_LIMIT: f64 = 0.5;
const MP4_BLOCK_LIMIT: f64 = 8.0;
const MOV_LIMIT: f64 = 1.0;

/// The block limit catches what the mean averages away (critic M11).
#[test]
fn a_misplaced_bar_hides_in_the_mean_but_not_in_a_block() {
    let a = image::RgbaImage::from_pixel(320, 180, image::Rgba([0, 0, 0, 255]));
    let mut b = a.clone();
    for (x, y, p) in b.enumerate_pixels_mut() {
        if x < 16 && y < 16 {
            p.0 = [12, 12, 12, 255];
        }
    }
    assert!(mean_abs_rgb(&a, &b) <= MP4_LIMIT);
    assert!(max_block_rgb(&a, &b) > MP4_BLOCK_LIMIT);
    assert_eq!(max_block_rgb(&a, &a), 0.0);
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/accept-4k")
}

/// Frame `n` of `file` as RGBA, decoded by ffmpeg.
fn decode(file: &Path, n: u32) -> image::RgbaImage {
    let out = std::process::Command::new(resolve_ffmpeg().unwrap())
        .args(["-v", "error", "-i"])
        .arg(file)
        .args(["-vf", &format!("trim=start_frame={n}:end_frame={}", n + 1)])
        .args([
            "-frames:v",
            "1",
            "-pix_fmt",
            "rgba",
            "-f",
            "image2pipe",
            "-c:v",
            "png",
            "-",
        ])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    image::load_from_memory(&out.stdout)
        .expect("a png")
        .to_rgba8()
}

/// Mean absolute difference of the R, G and B channels, in 0..=255 units.
fn mean_abs_rgb(a: &image::RgbaImage, b: &image::RgbaImage) -> f64 {
    assert_eq!(a.dimensions(), b.dimensions());
    let total: u64 = a
        .pixels()
        .zip(b.pixels())
        .map(|(p, q)| {
            (0..3)
                .map(|c| u64::from(p.0[c].abs_diff(q.0[c])))
                .sum::<u64>()
        })
        .sum();
    total as f64 / (u64::from(a.width()) * u64::from(a.height()) * 3) as f64
}

/// The worst [`mean_abs_rgb`] over 16x16 blocks (smaller at the edges).
fn max_block_rgb(a: &image::RgbaImage, b: &image::RgbaImage) -> f64 {
    let (w, h) = a.dimensions();
    let block = |img, x, y| image::imageops::crop_imm(img, x, y, 16, 16).to_image();
    (0..h)
        .step_by(16)
        .flat_map(|y| (0..w).step_by(16).map(move |x| (x, y)))
        .map(|(x, y)| mean_abs_rgb(&block(a, x, y), &block(b, x, y)))
        .fold(0.0, f64::max)
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "renders 4K60 twice; run by hand with --ignored --nocapture"]
async fn four_k_sixty_mp4_and_alpha_mov() {
    if regent_media::infra::browser::discover_browser().is_err()
        || resolve_ffmpeg().is_none()
        || resolve_ffprobe().is_none()
    {
        eprintln!("skipped: needs a browser, ffmpeg and ffprobe");
        return;
    }
    let dir = fixture();
    let comp = Composition::load(&dir).unwrap();
    assert_eq!(comp.frames(), 600);
    let out = tempfile::tempdir().unwrap();

    let mp4 = out.path().join("accept.mp4");
    let r = render(&dir, ExportFormat::Mp4(VideoCodec::H264), &mp4)
        .await
        .expect("mp4 renders");
    let p = r.probe.as_ref().expect("probed");
    println!(
        "MP4 render: {} ms ({:.1} s), probe {p:?}",
        r.elapsed_ms,
        r.elapsed_ms as f64 / 1000.0
    );
    println!(
        "MP4 blocked={:?} page_errors={:?}",
        r.blocked, r.page_errors
    );
    assert_eq!(
        (p.codec.as_str(), p.width, p.height, p.fps, p.frames),
        ("h264", 3840, 2160, 60.0, 600)
    );

    let mov = out.path().join("accept.mov");
    let r = render(&dir, ExportFormat::Mov, &mov)
        .await
        .expect("mov renders");
    let p = r.probe.as_ref().expect("probed");
    println!(
        "MOV render: {} ms ({:.1} s), probe {p:?}",
        r.elapsed_ms,
        r.elapsed_ms as f64 / 1000.0
    );
    println!(
        "MOV size: {} MB",
        std::fs::metadata(&mov).unwrap().len() / 1_000_000
    );
    assert_eq!(
        (p.codec.as_str(), p.width, p.height, p.fps, p.frames),
        ("prores", 3840, 2160, 60.0, 600)
    );
    assert!(p.pix_fmt.starts_with("yuva444"), "{}", p.pix_fmt);
    let transparent = sample_alpha(&mov, 5.0).await.unwrap();
    println!("MOV has transparent pixels at 5.0 s: {transparent}");
    assert!(transparent);

    // The browser's own picture at the same moments.
    let session = PageSession::open(&dir, &comp).await.expect("opens");
    for n in FRAMES {
        session.seek(f64::from(n) * 1000.0 / 60.0).await.unwrap();
        let shot = image::load_from_memory(&session.capture_png().await.unwrap())
            .unwrap()
            .to_rgba8();
        let (m4, mv) = (decode(&mp4, n), decode(&mov, n));
        let (m, mb) = (mean_abs_rgb(&m4, &shot), max_block_rgb(&m4, &shot));
        let v = mean_abs_rgb(&mv, &shot);
        println!(
            "frame {n}: MP4 mean {m:.3}/255, worst 16x16 block {mb:.3}/255; MOV mean {v:.3}/255"
        );
        assert!(m <= MP4_LIMIT, "mp4 frame {n} differs by {m}");
        assert!(
            mb <= MP4_BLOCK_LIMIT,
            "mp4 frame {n} has a block off by {mb}"
        );
        assert!(v <= MOV_LIMIT, "mov frame {n} differs by {v}");
    }
}
