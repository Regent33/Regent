//! ONNX Runtime allows one environment per program (`ort` refuses a second).
//! The engine runs models in three places: memory search (regent-embed),
//! cut-outs (regent-media) and reading text (paddle-ocr-rs). Whoever needs a
//! model first makes the environment here, and the others get the same one.

use ort::environment::Environment;
use std::sync::LazyLock;

/// # Errors
/// When ONNX Runtime does not start; the same answer every time.
pub fn environment() -> Result<&'static Environment, ort::Error> {
    static ONE: LazyLock<Result<Environment, String>> =
        LazyLock::new(|| ort::init().build().map_err(|e| e.to_string()));
    ONE.as_ref().map_err(|e| ort::Error::new(e.clone()))
}
