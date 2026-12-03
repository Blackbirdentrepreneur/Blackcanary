//! Shared domain types (spec §10.4). Wire format is snake_case.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtectionState {
    Stopped,
    Starting,
    Active,
    Degraded,
    Failed,
}

/// Spec §2.4 / §8.4. `Verified` may only be reported when the destination
/// input is actually confirmed; a running engine alone is
/// `ReadyButNotSelected` at best.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DestinationVerification {
    Verified,
    ReadyButNotSelected,
    Unverified,
    NotProtected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub sample_rates: Vec<u32>,
    pub channels: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoicePreset {
    pub id: String,
    pub display_name: String,
    pub model_id: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EngineStatus {
    pub state: ProtectionState,
    pub destination_verification: DestinationVerification,
    pub physical_input_id: Option<String>,
    pub virtual_output_available: bool,
    pub voice_preset_id: Option<String>,
    pub measured_latency_ms: Option<f32>,
    pub model_loaded: bool,
    pub last_error_code: Option<String>,
}

impl EngineStatus {
    pub fn stopped() -> Self {
        Self {
            state: ProtectionState::Stopped,
            destination_verification: DestinationVerification::NotProtected,
            physical_input_id: None,
            virtual_output_available: false,
            voice_preset_id: None,
            measured_latency_ms: None,
            model_loaded: false,
            last_error_code: None,
        }
    }

    /// Derive the verification state honestly. The engine has no way to
    /// see which input a destination app chose, so unless a platform signal
    /// says otherwise (`destination_confirmed`), the best it can claim is
    /// "ready".
    pub fn derive_verification(
        state: ProtectionState,
        virtual_output_available: bool,
        destination_confirmed: Option<bool>,
    ) -> DestinationVerification {
        if state != ProtectionState::Active || !virtual_output_available {
            return DestinationVerification::NotProtected;
        }
        match destination_confirmed {
            Some(true) => DestinationVerification::Verified,
            Some(false) => DestinationVerification::ReadyButNotSelected,
            None => DestinationVerification::Unverified,
        }
    }
}

/// Non-audio diagnostics (spec §10.3 `get_diagnostics`). Must never
/// contain samples, transcripts or embeddings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Diagnostics {
    pub engine_version: String,
    pub model_id: Option<String>,
    pub model_version: Option<String>,
    pub internal_sample_rate: Option<u32>,
    pub measured_latency_ms: Option<f32>,
    pub dropped_samples_total: u64,
    pub deadline_misses_total: u64,
    pub uptime_s: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn running_engine_is_never_verified_by_itself() {
        assert_eq!(
            EngineStatus::derive_verification(ProtectionState::Active, true, None),
            DestinationVerification::Unverified
        );
        assert_eq!(
            EngineStatus::derive_verification(ProtectionState::Active, true, Some(false)),
            DestinationVerification::ReadyButNotSelected
        );
    }

    #[test]
    fn not_protected_when_inactive_or_no_device() {
        for s in [
            ProtectionState::Stopped,
            ProtectionState::Starting,
            ProtectionState::Degraded,
            ProtectionState::Failed,
        ] {
            assert_eq!(
                EngineStatus::derive_verification(s, true, Some(true)),
                DestinationVerification::NotProtected
            );
        }
        assert_eq!(
            EngineStatus::derive_verification(ProtectionState::Active, false, Some(true)),
            DestinationVerification::NotProtected
        );
    }
}
