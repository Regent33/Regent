use super::*;

#[test]
fn modnet_input_is_512_on_the_short_side_in_multiples_of_32() {
    assert_eq!(model_size(1920, 1080), (896, 512));
    assert_eq!(model_size(1080, 1920), (512, 896));
    assert_eq!(model_size(3840, 2160), (896, 512));
    assert_eq!(model_size(640, 640), (512, 512));
    // A phone's odd size still lands on multiples of 32.
    let (w, h) = model_size(1170, 2532);
    assert_eq!((w % 32, h % 32, w.min(h)), (0, 0, 512));
}

/// Critic I7: an 8192x32 strip asked for a 131072x512 input (805 MB of f32
/// before the model's own memory). The long side is capped instead.
#[test]
fn an_extreme_aspect_ratio_cannot_blow_up_the_model_input() {
    assert_eq!(model_size(8192, 32), (LONG_SIDE, 32));
    assert_eq!(model_size(32, 8192), (32, LONG_SIDE));
    let (w, h) = model_size(3840, 600);
    assert!(w <= LONG_SIDE && h % 32 == 0 && h < SHORT_SIDE, "{w}x{h}");
    assert!(check_size(3840, 2160).is_ok() && check_size(2160, 3840).is_ok());
    let why = check_size(8192, 32).unwrap_err().to_string();
    assert!(why.contains("8192x32"), "{why}");
    assert!(check_size(4000, 4000).is_err());
}

#[test]
fn a_matte_is_stretched_back_bilinear() {
    let same = [0u8, 255, 255, 0];
    assert_eq!(upscale(&same, (2, 2), (2, 2)), same, "same size: untouched");
    assert_eq!(upscale(&[0, 255], (2, 1), (4, 1)), [0, 64, 191, 255]);
    let big = upscale(&[255, 0], (2, 1), (1920, 1080));
    assert_eq!(big.len(), 1920 * 1080);
    assert_eq!((big[0], big[1919], big[1080 * 1920 - 1]), (255, 0, 0));
}

#[test]
fn alpha_smoothing_damps_a_one_frame_flicker() {
    // A pixel that is subject, drops out for one frame, then is subject again.
    let mut prev: Option<Vec<f32>> = None;
    let mut seen = Vec::new();
    for raw in [1.0f32, 1.0, 0.0, 1.0] {
        let mut cur = vec![raw];
        smooth(prev.as_deref(), &mut cur);
        seen.push(cur[0]);
        prev = Some(cur);
    }
    assert_eq!(seen[1], 1.0, "a steady matte stays put");
    assert!(
        seen[2] >= 0.3,
        "the dropout is damped, not followed: {}",
        seen[2]
    );
    assert!(seen[3] > seen[2], "and recovers");
}

#[test]
fn a_frame_keeps_its_subject_or_its_background() {
    let rgb = [10u8, 20, 30, 40, 50, 60];
    let alpha = [255u8, 0];
    let subject = frame_out(&rgb, &alpha, Keep::Subject, None);
    assert_eq!(subject, [10, 20, 30, 255, 40, 50, 60, 0]);
    let background = frame_out(&rgb, &alpha, Keep::Background, None);
    assert_eq!(background, [10, 20, 30, 0, 40, 50, 60, 255]);
    // With a clean plate, the subject is painted over: opaque RGB.
    let plate = [200u8, 200, 200, 7, 7, 7];
    let filled = frame_out(&rgb, &alpha, Keep::Background, Some(&plate));
    assert_eq!(filled, [200, 200, 200, 40, 50, 60]);
}

#[test]
fn keep_reads_the_two_words_only() {
    assert_eq!(Keep::parse("subject").unwrap(), Keep::Subject);
    assert_eq!(Keep::parse("background").unwrap(), Keep::Background);
    assert!(
        Keep::parse("person")
            .unwrap_err()
            .to_string()
            .contains("subject or background")
    );
}
