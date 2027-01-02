use super::tests::{has, ops, run, run_to};
use super::*;

fn op(json: &str) -> EditOp {
    ops(&format!("[{json}]")).remove(0)
}

#[test]
fn chroma_key_needs_an_alpha_format() {
    let key = op(r##"{"op":"chroma_key","color":"#00ff00"}"##);
    let err = run(&key, true).unwrap_err().to_string();
    assert!(err.contains("mov or webm"), "{err}");
    let webm = run_to(&key, true, ExportFormat::Webm).unwrap();
    has(
        &webm,
        &[
            "-vf chromakey=color=0x00ff00:similarity=0.1:blend=0.05,despill=type=green",
            "-pix_fmt yuva420p",
        ],
    );
    let blue = run_to(
        &op(r##"{"op":"chroma_key","color":"#1030F0","similarity":0.3,"blend":0.2}"##),
        false,
        ExportFormat::Mov,
    )
    .unwrap();
    assert!(blue.contains("chromakey=color=0x1030f0:similarity=0.3:blend=0.2,despill=type=blue"));
    let bg = op(r#"{"op":"background_key","threshold":0.1}"#);
    assert!(run(&bg, false).is_err(), "background_key too needs alpha");
    let mov = run_to(&bg, false, ExportFormat::Mov).unwrap();
    assert!(
        mov.contains("backgroundkey=threshold=0.1:similarity=0.1:blend=0"),
        "{mov}"
    );
}

#[test]
fn only_hex_colours_are_accepted() {
    for bad in ["green", "#0f0", "00ff00", "#00ff0g", "#00ff00;drawtext"] {
        let key = op(&format!(r#"{{"op":"chroma_key","color":"{bad}"}}"#));
        let err = run_to(&key, false, ExportFormat::Webm)
            .unwrap_err()
            .to_string();
        assert!(err.contains("#rrggbb"), "{bad}: {err}");
    }
    let wide = op(r##"{"op":"chroma_key","color":"#00ff00","similarity":2}"##);
    assert!(run_to(&wide, false, ExportFormat::Webm).is_err());
}

#[test]
fn colour_values_are_bounded() {
    let ok = op(r#"{"op":"color","brightness":0.1,"contrast":1.2,"saturation":0,"gamma":2}"#);
    let args = run(&ok, false).unwrap();
    assert!(
        args.contains("-vf eq=brightness=0.1:contrast=1.2:saturation=0:gamma=2"),
        "{args}"
    );
    let some = run(&op(r#"{"op":"color","saturation":1.5}"#), false).unwrap();
    assert!(some.contains("-vf eq=saturation=1.5 "), "{some}");
    for bad in [
        r#"{"op":"color","brightness":1.5}"#,
        r#"{"op":"color","contrast":-1}"#,
        r#"{"op":"color","saturation":4}"#,
        r#"{"op":"color","gamma":0}"#,
        r#"{"op":"color"}"#,
    ] {
        assert!(run(&op(bad), false).is_err(), "{bad}");
    }
}

#[test]
fn duck_uses_sidechaincompress() {
    let duck = op(r#"{"op":"audio_mix","input":"/x/m.mp3","volume":0.5,"duck":true}"#);
    let args = run(&duck, true).unwrap();
    has(
        &args,
        &[
            "[0:a]asplit=2[a0][key]",
            "[1:a]volume=0.5[m];[m][key]sidechaincompress=",
            "[a0][md]amix=inputs=2:normalize=0:duration=first[a]",
        ],
    );
    // Nothing to duck under: just the music.
    let alone = run(&duck, false).unwrap();
    assert!(
        alone.contains("[1:a]volume=0.5[a]") && !alone.contains("sidechain"),
        "{alone}"
    );
    let loud = run(&op(r#"{"op":"loudnorm","target":-16}"#), true).unwrap();
    assert!(
        loud.contains("-af volume=0.00dB,") && loud.contains(",aresample=48000"),
        "{loud}"
    );
    // How it is mastered is found out, never taken from the model.
    let given = serde_json::from_str::<EditOp>(r#"{"op":"loudnorm","master":{}}"#);
    assert!(given.is_err(), "{given:?}");
    assert!(run(&op(r#"{"op":"loudnorm","target":-40}"#), true).is_err());
    assert!(
        run(&op(r#"{"op":"loudnorm"}"#), false).is_err(),
        "no sound to level"
    );
}
