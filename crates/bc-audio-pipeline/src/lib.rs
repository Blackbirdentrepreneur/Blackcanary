//! Audio pipeline building blocks (spec §4.1, §4.2).
//!
//! Everything in this crate that is called from an audio callback is
//! allocation-free after construction: buffers are preallocated and
//! bounded, and overflow/underflow behaviour is explicit.
//!
//! Resampling is intentionally **not** implemented here yet: the spec
//! requires a high-quality stateful resampler, and the choice (e.g.
//! `rubato`) is recorded in an ADR once the model sample rate is fixed by
//! the Phase 1 benchmark.

pub mod gate;
pub mod ring;
pub mod validate;

pub use gate::FailClosedGate;
pub use ring::{PushResult, SampleRing};
pub use validate::{validate_frame, FrameError};
