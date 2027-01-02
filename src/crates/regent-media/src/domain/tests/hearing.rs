use super::*;

fn plain(lufs: f64, peak_db: f64, silences: Vec<[f64; 2]>) -> Heard {
    Heard {
        lufs,
        peak_db,
        silences,
    }
}

/// A 110 Hz bed with a short, bright hit at each of `hits` seconds.
fn bed_with(hits: &[f64], seconds: f64) -> Vec<f32> {
    let rate = f64::from(RATE);
    let wave = |t: f64, hz: f64| (t * hz * std::f64::consts::TAU).sin();
    (0..(seconds * rate) as usize)
        .map(|n| {
            let t = n as f64 / rate;
            let hit: f64 = (hits.iter().filter(|h| t >= **h))
                .map(|h| 0.3 * (-(t - h) * 40.0).exp() * wave(t - h, 1800.0))
                .sum();
            (0.2 * wave(t, 110.0) + hit) as f32
        })
        .collect()
}

#[test]
fn hits_are_found_over_a_bed_to_the_hundredth() {
    let hits = [0.5, 1.0, 1.73, 3.2];
    let found = starts(&bed_with(&hits, 4.0));
    // The bed itself starts at 0.
    let found: Vec<f64> = found.into_iter().filter(|s| *s > 0.1).collect();
    assert_eq!(found.len(), hits.len(), "{found:?}");
    for (f, h) in found.iter().zip(hits) {
        assert!((f - h).abs() <= 0.01, "{f} for {h}");
    }
    assert!(starts(&[]).is_empty() && starts(&vec![0.0; 16_000]).is_empty());
}

#[test]
fn ffmpegs_log_gives_the_silences_and_the_cuts() {
    let log = "[silencedetect @ 0] silence_start: -0.001\n[silencedetect @ 0] silence_end: 1.25 | \
               silence_duration: 1.25\n[scdet @ 0] lavfi.scd.score: 24.300, lavfi.scd.time: 3.5\n\
               [silencedetect @ 0] silence_start: 8.004\n[scdet @ 0] lavfi.scd.score: 9.100, \
               lavfi.scd.time: 7\n";
    let level = Level {
        lufs: -14.2,
        peak_db: -1.9,
    };
    assert_eq!(
        heard(level, log, 10.0),
        plain(-14.2, -1.9, vec![[0.0, 1.25], [8.0, 10.0]])
    );
    assert_eq!(cuts(log), [3.5, 7.0]);
}

#[test]
fn every_cut_has_its_sound_and_the_worst_comes_first() {
    let heard = plain(-19.0, -0.4, vec![[8.0, 8.6], [12.0, 14.0]]);
    let film = film_sound(heard, &[2.0, 4.0, 6.0, 9.0], &[2.01, 4.12, 5.7, 7.0]);
    let off: Vec<_> = film.cuts.iter().map(|c| c.sound_off_s.unwrap()).collect();
    assert_eq!(off, [0.01, 0.12, -0.3, -2.0]);
    let said: Vec<&str> = film.faults.iter().map(|f| &f[..f.len().min(38)]).collect();
    assert_eq!(
        said,
        [
            "the peak is -0.4 dB: over -1 it can cr",
            "-19 LUFS, not -14: too quiet: short so",
            "no sound from 12 to 14 s",
            "the sound for the cut at 6 s comes 0.3",
            "the sound for the cut at 4 s comes 0.1",
        ]
    );
    let fine = film_sound(plain(-14.3, -1.8, vec![]), &[2.0], &[]);
    let text = serde_json::to_string(&fine).unwrap();
    assert_eq!(
        text,
        r#"{"lufs":-14.3,"peak_db":-1.8,"silences":[],"cuts":[{"at_s":2.0,"sound_off_s":null}]}"#
    );
}
