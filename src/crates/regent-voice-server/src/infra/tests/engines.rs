use super::*;

#[test]
fn whisper_probe_prefers_int8_and_needs_all_three_files() {
    let dir = tempfile::tempdir().unwrap();
    let touch = |n: &str| std::fs::write(dir.path().join(n), b"x").unwrap();
    touch("tiny.en-encoder.onnx");
    touch("tiny.en-decoder.onnx");
    assert!(probe_whisper(dir.path()).is_none(), "tokens missing");
    touch("tiny.en-tokens.txt");
    touch("tiny.en-encoder.int8.onnx");
    let files = probe_whisper(dir.path()).unwrap();
    assert!(
        files.encoder.ends_with("tiny.en-encoder.int8.onnx"),
        "int8 preferred"
    );
    assert!(files.decoder.ends_with("tiny.en-decoder.onnx"));
}
