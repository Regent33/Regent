use super::*;

const LOG: &str = "[Parsed_ebur128_0 @ 0] Summary:\n\n  Integrated loudness:\n    I:         -23.4 LUFS\n    \
    Threshold: -33.5 LUFS\n\n  Loudness range:\n    LRA:         3.1 LU\n    Threshold: -43.5 LUFS\n    \
    LRA low:   -25.0 LUFS\n    LRA high:  -21.9 LUFS\n\n  True peak:\n    Peak:       -5.2 dBFS\n";

#[test]
fn the_meters_summary_is_read() {
    let want = Level {
        lufs: -23.4,
        peak_db: -5.2,
    };
    assert_eq!(level(LOG), Some(want));
    assert_eq!(level("no sound here"), None);
    let silent = LOG.replace("-23.4", "-70.0").replace("-5.2", "-inf");
    assert_eq!(Master::first(level(&silent).unwrap(), TARGET), None);
}

#[test]
fn the_gain_reaches_the_target_and_spares_the_peaks() {
    let at = |lufs, peak_db| {
        Master::first(Level { lufs, peak_db }, TARGET)
            .unwrap()
            .gain_db
    };
    // Quiet enough to only turn it up, and too loud: turned down.
    assert_eq!((at(-20.0, -12.0), at(-8.0, 0.5)), (6.0, -6.0));
    // A lone click is never pushed more than 10 dB into the limiter.
    assert_eq!(at(-45.0, -3.0), 11.0);
    let made = Master::first(
        Level {
            lufs: -23.4,
            peak_db: -5.2,
        },
        TARGET,
    )
    .unwrap()
    .filters();
    assert!(
        made.starts_with("volume=9.40dB,") && made.contains("limit=0.7943:"),
        "{made}"
    );
}

#[test]
fn what_the_encoder_did_is_corrected_until_it_is_right() {
    let mix = Level {
        lufs: -23.4,
        peak_db: -8.0,
    };
    let first = Master::first(mix, TARGET).unwrap();
    // Encoded it is 1.2 LU short, and a peak got through to -0.5.
    let next = first
        .corrected(
            mix,
            Level {
                lufs: -15.2,
                peak_db: -0.5,
            },
            TARGET,
        )
        .unwrap();
    assert!(
        (next.gain_db - 10.6).abs() < 1e-9 && (next.ceiling_db + 2.8).abs() < 1e-9,
        "{next:?}"
    );
    assert_eq!(
        next.corrected(
            mix,
            Level {
                lufs: -14.2,
                peak_db: -1.5
            },
            TARGET
        ),
        None
    );
    // At the most the limiter may take: nothing left to try.
    let click = Level {
        lufs: -45.0,
        peak_db: -3.0,
    };
    let most = Master::first(click, TARGET).unwrap();
    assert_eq!(
        most.corrected(
            click,
            Level {
                lufs: -35.0,
                peak_db: -2.0
            },
            TARGET
        ),
        None
    );
}

#[test]
fn a_target_out_of_reach_is_refused() {
    assert_eq!(target(None).unwrap(), TARGET);
    assert_eq!(target(Some(-23.0)).unwrap(), -23.0);
    for bad in [-40.0, 0.0, f64::NAN] {
        assert!(target(Some(bad)).is_err(), "{bad}");
    }
}
