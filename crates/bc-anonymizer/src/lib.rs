//! Anonymization engine contract (spec §10.5) and the fail-closed runner
//! that every engine implementation is driven through.
//!
//! No model is integrated yet: model selection is gated on the Phase 1
//! benchmark and licence review (spec §5.1, rule 9). Concrete adapters
//! (ONNX Runtime / Core ML) will live behind the [`AnonymizationEngine`]
//! trait so the engine is not coupled to one runtime (ADR-0001).

pub mod runner;

pub use runner::{BlockOutcome, EngineRunner, RunnerConfig};

use std::fmt;

/// A model that has already passed manifest signature/checksum
/// verification (`bc-model-manifest`). Engines must refuse anything else.
#[derive(Debug, Clone, PartialEq)]
pub struct VerifiedModel {
    pub model_id: String,
    pub version: String,
    pub sample_rate: u32,
    /// Samples per inference step at `sample_rate`. Models with lookahead
    /// or overlap may produce a different number per call; see
    /// [`ProcessMetrics::produced_samples`].
    pub frame_size: usize,
    /// Algorithmic lookahead in samples (counts toward latency budget).
    pub lookahead: usize,
    pub artifact_path: std::path::PathBuf,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ProcessMetrics {
    pub inference_duration_us: u64,
    pub produced_samples: usize,
    pub underflow: bool,
    pub overflow: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineError {
    NotLoaded,
    UnknownPreset(String),
    Inference(String),
    InvalidModel(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::NotLoaded => write!(f, "model not loaded"),
            EngineError::UnknownPreset(p) => write!(f, "unknown preset: {p}"),
            EngineError::Inference(e) => write!(f, "inference failed: {e}"),
            EngineError::InvalidModel(e) => write!(f, "invalid model: {e}"),
        }
    }
}

impl std::error::Error for EngineError {}

/// Contract for an anonymization model runtime.
///
/// Rules for implementors:
/// - `process` must write **only synthesized audio** into `output`. It must
///   never copy `input` to `output`, even on error.
/// - `reset_session` must select a synthetic target identity; it must never
///   derive the target from the current speaker (spec §2.3).
/// - No original-speaker embeddings may be persisted.
pub trait AnonymizationEngine: Send {
    fn load(&mut self, model: &VerifiedModel) -> Result<(), EngineError>;
    fn reset_session(&mut self, preset_id: &str) -> Result<(), EngineError>;
    fn process(
        &mut self,
        input: &[f32],
        output: &mut [f32],
        frame_count: usize,
    ) -> Result<ProcessMetrics, EngineError>;
    fn shutdown(&mut self);
}
