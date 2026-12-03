//! Device enumeration (spec §3.3 `device-manager`).
//!
//! Platform backends arrive in Phase 2. This crate defines the rule that
//! the Black Canary virtual microphone is never offered as a *physical
//! input* (that would create a feedback loop and could confuse the
//! "verified" state).

pub const VIRTUAL_MIC_NAME: &str = "Black Canary Microphone";
/// Stable device UID published by the macOS driver (spec §6.2).
pub const VIRTUAL_MIC_UID: &str = "cc.black-bird.blackcanary.virtualmic";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub sample_rates: Vec<u32>,
    pub channels: u16,
    pub is_input: bool,
}

impl DeviceInfo {
    pub fn is_black_canary(&self) -> bool {
        self.id == VIRTUAL_MIC_UID
    }
}

pub trait DeviceBackend {
    fn devices(&self) -> Vec<DeviceInfo>;
}

/// Physical inputs the user may pick from.
pub fn selectable_physical_inputs(all: &[DeviceInfo]) -> Vec<DeviceInfo> {
    all.iter()
        .filter(|d| d.is_input && !d.is_black_canary() && d.channels > 0)
        .cloned()
        .collect()
}

pub fn virtual_mic_available(all: &[DeviceInfo]) -> bool {
    all.iter().any(|d| d.is_input && d.is_black_canary())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(id: &str, input: bool) -> DeviceInfo {
        DeviceInfo {
            id: id.into(),
            name: id.into(),
            is_default: false,
            sample_rates: vec![48_000],
            channels: 1,
            is_input: input,
        }
    }

    #[test]
    fn virtual_mic_is_never_a_physical_choice() {
        let all = vec![
            dev("BuiltInMic", true),
            dev(VIRTUAL_MIC_UID, true),
            dev("Speakers", false),
        ];
        let sel = selectable_physical_inputs(&all);
        assert_eq!(sel.len(), 1);
        assert_eq!(sel[0].id, "BuiltInMic");
        assert!(virtual_mic_available(&all));
    }

    #[test]
    fn missing_virtual_mic_detected() {
        assert!(!virtual_mic_available(&[dev("BuiltInMic", true)]));
    }
}
