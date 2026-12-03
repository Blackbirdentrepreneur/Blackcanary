//! Producer side of the engine → virtual microphone transport
//! (spec §3.3 `audio-output`, §6.2).
//!
//! The transport mechanism is decided in the Phase 3 driver proof of
//! concept (ADR-0002). The leading option is a preallocated shared-memory
//! ring buffer that the Audio Server Plug-in reads from its IO callback.
//!
//! Whatever the mechanism, these properties are required and tested:
//! - The driver reads **only** what the engine publishes. It never opens
//!   the physical microphone.
//! - If no producer is attached, or the producer's heartbeat is stale, the
//!   driver outputs silence.
//! - The engine publishes only post-gate audio (see
//!   `bc_audio_pipeline::FailClosedGate`).

/// Header layout shared with the driver. Versioned so engine and driver can
/// refuse to talk across incompatible builds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SharedRingHeader {
    pub magic: u32,
    pub layout_version: u32,
    pub sample_rate: u32,
    pub capacity_frames: u32,
    /// Monotonic write position in frames (producer-owned).
    pub write_pos: u64,
    /// Monotonic host time of the last publish, used by the driver as a
    /// liveness heartbeat.
    pub last_publish_host_time: u64,
    /// 1 while the engine is Active and publishing transformed audio.
    pub producer_active: u32,
    pub _reserved: u32,
}

pub const RING_MAGIC: u32 = 0x4243_4D31; // "BCM1"
pub const RING_LAYOUT_VERSION: u32 = 1;

/// Driver-side decision, implemented in C/C++ in the plug-in and mirrored
/// here so the rule is unit-tested in one place.
pub fn driver_should_output_silence(
    header: &SharedRingHeader,
    now_host_time: u64,
    max_staleness: u64,
) -> bool {
    header.magic != RING_MAGIC
        || header.layout_version != RING_LAYOUT_VERSION
        || header.producer_active != 1
        || now_host_time.saturating_sub(header.last_publish_host_time) > max_staleness
}

/// Engine-side publisher. Phase 3 provides the macOS implementation.
pub trait VirtualMicPublisher {
    type Error: std::error::Error;
    fn attach(&mut self, sample_rate: u32) -> Result<(), Self::Error>;
    /// Publish gated, transformed audio. Must be wait-free.
    fn publish(&mut self, frames: &[f32]);
    /// Mark producer inactive so the driver emits silence immediately.
    fn detach(&mut self);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn healthy() -> SharedRingHeader {
        SharedRingHeader {
            magic: RING_MAGIC,
            layout_version: RING_LAYOUT_VERSION,
            sample_rate: 48_000,
            capacity_frames: 4_800,
            write_pos: 1000,
            last_publish_host_time: 1_000,
            producer_active: 1,
            _reserved: 0,
        }
    }

    #[test]
    fn healthy_producer_plays() {
        assert!(!driver_should_output_silence(&healthy(), 1_010, 100));
    }

    #[test]
    fn stale_producer_is_silent() {
        assert!(driver_should_output_silence(&healthy(), 5_000, 100));
    }

    #[test]
    fn inactive_producer_is_silent() {
        let mut h = healthy();
        h.producer_active = 0;
        assert!(driver_should_output_silence(&h, 1_010, 100));
    }

    #[test]
    fn uninitialised_or_mismatched_layout_is_silent() {
        let mut h = healthy();
        h.magic = 0;
        assert!(driver_should_output_silence(&h, 1_010, 100));
        let mut h = healthy();
        h.layout_version = 99;
        assert!(driver_should_output_silence(&h, 1_010, 100));
    }
}
