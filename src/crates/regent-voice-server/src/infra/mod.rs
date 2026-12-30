#[cfg(feature = "local-onnx")]
mod all_day;
#[cfg(feature = "local-onnx")]
pub mod call_asr;
#[cfg(feature = "local-onnx")]
pub mod call_tts;
pub mod deacon;
#[cfg(feature = "local-onnx")]
pub mod download;
pub mod engines;
#[cfg(feature = "local-onnx")]
mod hosted;
pub mod http;
#[cfg(feature = "local-onnx")]
pub mod key_ring;
#[cfg(feature = "local-onnx")]
mod local;
pub mod locate;
#[cfg(feature = "local-onnx")]
mod memory;
#[cfg(feature = "local-onnx")]
pub mod onnx;
#[cfg(feature = "local-onnx")]
pub mod parakeet;
#[cfg(feature = "local-onnx")]
mod quick_kokoro;
#[cfg(feature = "local-onnx")]
pub mod riva_link;
#[cfg(feature = "local-onnx")]
pub mod sherpa;
pub mod spawn;
