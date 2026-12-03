//! Physical microphone capture (spec §3.3 `audio-capture`).
//!
//! Phase 2 implements a Core Audio backend (likely via `cpal`; decision
//! recorded in an ADR once the Phase 2 spike confirms callback behaviour
//! and device-change notifications on macOS).
//!
//! Contract for every backend:
//! - The device callback only copies samples into a preallocated ring
//!   (no allocation, I/O, logging, locks or model calls).
//! - Captured audio never leaves process memory and is never written to
//!   disk or logs.
//! - Device removal is reported as an event so the privacy controller can
//!   fail closed.

/// Events a capture backend reports to the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureEvent {
    Started { sample_rate: u32, channels: u16 },
    DeviceRemoved,
    StreamError(String),
    Stopped,
}

/// Configuration requested from the device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureConfig {
    pub device_id: String,
    /// Preferred device rate; the backend negotiates (spec §4.1: 44.1/48 kHz).
    pub preferred_sample_rate: u32,
    /// Device buffer size in frames.
    pub buffer_frames: u32,
}

/// Real-time sample sink: receives interleaved f32 samples. Must be wait-free.
pub type SampleSink = Box<dyn FnMut(&[f32]) + Send>;
/// Non-real-time event sink.
pub type EventSink = Box<dyn FnMut(CaptureEvent) + Send>;

/// Platform capture backend. Implementations live behind cfg(target_os).
pub trait CaptureBackend {
    type Error: std::error::Error;

    /// Open the device and start delivering samples. `sink` is called from
    /// the real-time thread with interleaved f32 samples and must be
    /// wait-free.
    fn start(
        &mut self,
        config: &CaptureConfig,
        sink: SampleSink,
        events: EventSink,
    ) -> Result<(), Self::Error>;

    fn stop(&mut self);
}

/// Downmix interleaved multi-channel audio to mono in place into `out`.
/// Allocation-free; `out.len()` must be `interleaved.len() / channels`.
pub fn downmix_to_mono(interleaved: &[f32], channels: usize, out: &mut [f32]) {
    debug_assert!(channels > 0);
    debug_assert_eq!(out.len(), interleaved.len() / channels);
    let inv = 1.0 / channels as f32;
    for (o, frame) in out.iter_mut().zip(interleaved.chunks_exact(channels)) {
        *o = frame.iter().sum::<f32>() * inv;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downmix_stereo() {
        let mut out = [0.0; 2];
        downmix_to_mono(&[1.0, 0.0, 0.5, 0.5], 2, &mut out);
        assert_eq!(out, [0.5, 0.5]);
    }

    #[test]
    fn mono_is_identity() {
        let mut out = [0.0; 3];
        downmix_to_mono(&[0.1, 0.2, 0.3], 1, &mut out);
        assert_eq!(out, [0.1, 0.2, 0.3]);
    }
}
