//! MODNet on the CPU through ONNX Runtime (`ort`, the runtime the deacon
//! already links): one RGB frame at the model's size in (ffmpeg scales it),
//! the subject's alpha at that size out. The model comes from
//! `setup_matting` after the owner's approval; it is never bundled.

use crate::domain::error::MediaError;
use ndarray::Array4;
use ort::session::Session;
use ort::session::builder::GraphOptimizationLevel;
use ort::value::Tensor;
use std::path::Path;

/// Where `setup_matting` puts the model, under `$REGENT_HOME`.
pub const MATTE_MODEL: &str = "models/matte/modnet.onnx";

pub struct Matter {
    session: Session,
    input: String,
}

fn ort_error(e: impl std::fmt::Display) -> MediaError {
    MediaError::Ffmpeg(format!("the cut-out model failed: {e}"))
}

/// What to say when the model is not installed.
#[must_use]
pub fn missing_model() -> MediaError {
    MediaError::Invalid(
        "matte needs the cut-out model, which is not installed yet; run setup_matting (a 26 MB \
         download from Hugging Face, which asks the user first)"
            .into(),
    )
}

impl Matter {
    /// The model, running on `threads` threads (0: as many as ONNX Runtime
    /// picks).
    pub fn open(path: &Path, threads: usize) -> Result<Matter, MediaError> {
        if !path.is_file() {
            return Err(missing_model());
        }
        let shared = regent_onnx::environment().map_err(ort_error)?;
        let session = Session::builder(shared)
            .map_err(ort_error)?
            .with_optimization_level(GraphOptimizationLevel::All)
            .map_err(ort_error)?
            .with_intra_threads(threads)
            .map_err(ort_error)?
            .commit_from_file(path)
            .map_err(ort_error)?;
        let input = session
            .inputs()
            .first()
            .map(|i| i.name().to_owned())
            .ok_or_else(|| ort_error("the model has no input"))?;
        Ok(Matter { session, input })
    }

    /// The subject's alpha, one byte a pixel, for an RGB frame already at the
    /// model's size (`mw` x `mh`, from `model_size`). Unsmoothed: frames
    /// reach several models out of order, so the pipe smooths them in order.
    pub fn alpha(&mut self, rgb: &[u8], mw: u32, mh: u32) -> Result<Vec<u8>, MediaError> {
        let n = (mw * mh) as usize;
        if rgb.len() != n * 3 {
            return Err(ort_error(format!("a frame is not {mw}x{mh} RGB")));
        }
        // MODNet takes planar RGB scaled to -1..1.
        let mut planes = vec![0f32; n * 3];
        for (i, px) in rgb.as_chunks::<3>().0.iter().enumerate() {
            for (c, v) in px.iter().enumerate() {
                planes[c * n + i] = f32::from(*v) / 127.5 - 1.0;
            }
        }
        let input =
            Array4::from_shape_vec((1, 3, mh as usize, mw as usize), planes).map_err(ort_error)?;
        let tensor = Tensor::from_array(input).map_err(ort_error)?;
        let outputs = self
            .session
            .run(ort::inputs![self.input.clone() => tensor])
            .map_err(ort_error)?;
        let (_, matte) = outputs
            .iter()
            .next()
            .ok_or_else(|| ort_error("the model gave no output"))?;
        let cur = matte.try_extract_tensor::<f32>().map_err(ort_error)?.1;
        if cur.len() != (mw * mh) as usize {
            return Err(ort_error(format!(
                "a {} value matte for {mw}x{mh}",
                cur.len()
            )));
        }
        Ok(cur
            .iter()
            .map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
            .collect())
    }
}
