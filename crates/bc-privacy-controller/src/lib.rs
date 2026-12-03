//! Fail-closed protection state machine (spec §4.4, §11.3).
//!
//! Invariants enforced here:
//! - Output is allowed to carry audio **only** in [`ProtectionState::Active`].
//! - Any critical fault moves the controller to `Degraded`, which forces
//!   silence, then to `Failed`.
//! - There is no transition that bypasses the anonymizer, and there is no
//!   automatic recovery: leaving `Failed` requires an explicit user action
//!   followed by a full revalidation (`Starting` -> `Active`).
//!
//! This crate has no dependencies so it can be audited and tested in
//! isolation.

use std::fmt;

/// Engine protection state (spec §10.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProtectionState {
    Stopped,
    Starting,
    Active,
    Degraded,
    Failed,
}

impl ProtectionState {
    /// Whether transformed audio may reach the virtual microphone.
    /// Every other state must produce silence.
    pub const fn output_allowed(self) -> bool {
        matches!(self, ProtectionState::Active)
    }
}

/// Critical faults (spec §4.4). Each one forces silence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fault {
    ModelNotLoaded,
    InferenceError,
    DeadlineExceeded,
    InputDeviceRemoved,
    OutputDeviceRemoved,
    EngineShutdown,
    InvalidModelOutput,
    QueueOverflow,
    QueueUnderflow,
}

impl Fault {
    /// Stable machine-readable code used in IPC `last_error_code`.
    pub const fn code(self) -> &'static str {
        match self {
            Fault::ModelNotLoaded => "MODEL_NOT_LOADED",
            Fault::InferenceError => "INFERENCE_ERROR",
            Fault::DeadlineExceeded => "DEADLINE_EXCEEDED",
            Fault::InputDeviceRemoved => "INPUT_DEVICE_REMOVED",
            Fault::OutputDeviceRemoved => "OUTPUT_DEVICE_REMOVED",
            Fault::EngineShutdown => "ENGINE_SHUTDOWN",
            Fault::InvalidModelOutput => "INVALID_MODEL_OUTPUT",
            Fault::QueueOverflow => "QUEUE_OVERFLOW",
            Fault::QueueUnderflow => "QUEUE_UNDERFLOW",
        }
    }
}

/// Events that drive the state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// Explicit user request to start protection.
    UserStart,
    /// Explicit user request to stop protection.
    UserStop,
    /// Input device, model and output device all validated.
    ComponentsValidated,
    /// A critical fault was detected.
    Fault(Fault),
    /// Output has been forced to silence after a fault.
    SilenceConfirmed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransitionError {
    pub from: ProtectionState,
    pub event: Event,
}

impl fmt::Display for TransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid transition from {:?} on {:?}",
            self.from, self.event
        )
    }
}

impl std::error::Error for TransitionError {}

/// The protection state machine.
#[derive(Debug, Clone)]
pub struct PrivacyController {
    state: ProtectionState,
    last_fault: Option<Fault>,
}

impl Default for PrivacyController {
    fn default() -> Self {
        Self::new()
    }
}

impl PrivacyController {
    pub const fn new() -> Self {
        Self {
            state: ProtectionState::Stopped,
            last_fault: None,
        }
    }

    pub const fn state(&self) -> ProtectionState {
        self.state
    }

    pub const fn last_fault(&self) -> Option<Fault> {
        self.last_fault
    }

    pub const fn output_allowed(&self) -> bool {
        self.state.output_allowed()
    }

    /// Apply an event. Faults are always accepted (from any state) and
    /// always move toward silence; anything else that does not match the
    /// allowed graph is rejected and leaves the state unchanged.
    pub fn handle(&mut self, event: Event) -> Result<ProtectionState, TransitionError> {
        use Event as E;
        use ProtectionState as S;

        let next = match (self.state, event) {
            // Faults: always fail closed.
            (S::Starting | S::Active, E::Fault(f)) => {
                self.last_fault = Some(f);
                S::Degraded
            }
            (S::Degraded | S::Failed, E::Fault(f)) => {
                self.last_fault = Some(f);
                self.state
            }
            (S::Stopped, E::Fault(f)) => {
                self.last_fault = Some(f);
                S::Stopped
            }

            (S::Degraded, E::SilenceConfirmed) => S::Failed,

            // User control.
            (S::Stopped | S::Failed, E::UserStart) => {
                self.last_fault = None;
                S::Starting
            }
            (_, E::UserStop) => S::Stopped,

            // Only a full revalidation enables output.
            (S::Starting, E::ComponentsValidated) => S::Active,

            _ => {
                return Err(TransitionError {
                    from: self.state,
                    event,
                })
            }
        };
        self.state = next;
        Ok(next)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn active() -> PrivacyController {
        let mut c = PrivacyController::new();
        c.handle(Event::UserStart).unwrap();
        c.handle(Event::ComponentsValidated).unwrap();
        assert_eq!(c.state(), ProtectionState::Active);
        c
    }

    #[test]
    fn starts_stopped_and_silent() {
        let c = PrivacyController::new();
        assert_eq!(c.state(), ProtectionState::Stopped);
        assert!(!c.output_allowed());
    }

    #[test]
    fn only_active_allows_output() {
        for s in [
            ProtectionState::Stopped,
            ProtectionState::Starting,
            ProtectionState::Degraded,
            ProtectionState::Failed,
        ] {
            assert!(!s.output_allowed(), "{s:?} must be silent");
        }
        assert!(ProtectionState::Active.output_allowed());
    }

    #[test]
    fn every_fault_forces_silence_from_active() {
        let faults = [
            Fault::ModelNotLoaded,
            Fault::InferenceError,
            Fault::DeadlineExceeded,
            Fault::InputDeviceRemoved,
            Fault::OutputDeviceRemoved,
            Fault::EngineShutdown,
            Fault::InvalidModelOutput,
            Fault::QueueOverflow,
            Fault::QueueUnderflow,
        ];
        for f in faults {
            let mut c = active();
            c.handle(Event::Fault(f)).unwrap();
            assert_eq!(c.state(), ProtectionState::Degraded);
            assert!(!c.output_allowed());
            assert_eq!(c.last_fault(), Some(f));
            c.handle(Event::SilenceConfirmed).unwrap();
            assert_eq!(c.state(), ProtectionState::Failed);
        }
    }

    #[test]
    fn no_automatic_recovery() {
        let mut c = active();
        c.handle(Event::Fault(Fault::InferenceError)).unwrap();
        c.handle(Event::SilenceConfirmed).unwrap();
        // Validation alone cannot reactivate a failed engine.
        assert!(c.handle(Event::ComponentsValidated).is_err());
        assert_eq!(c.state(), ProtectionState::Failed);
        // Requires explicit user action, then full revalidation.
        c.handle(Event::UserStart).unwrap();
        assert_eq!(c.state(), ProtectionState::Starting);
        assert!(!c.output_allowed());
        c.handle(Event::ComponentsValidated).unwrap();
        assert!(c.output_allowed());
        assert_eq!(c.last_fault(), None);
    }

    #[test]
    fn fault_during_start_never_activates() {
        let mut c = PrivacyController::new();
        c.handle(Event::UserStart).unwrap();
        c.handle(Event::Fault(Fault::ModelNotLoaded)).unwrap();
        assert!(c.handle(Event::ComponentsValidated).is_err());
        assert!(!c.output_allowed());
    }

    #[test]
    fn stop_is_always_allowed_and_silent() {
        let mut c = active();
        c.handle(Event::UserStop).unwrap();
        assert_eq!(c.state(), ProtectionState::Stopped);
        assert!(!c.output_allowed());
    }

    #[test]
    fn cannot_skip_starting() {
        let mut c = PrivacyController::new();
        assert!(c.handle(Event::ComponentsValidated).is_err());
        assert_eq!(c.state(), ProtectionState::Stopped);
    }

    #[test]
    fn fault_codes_are_unique() {
        let codes = [
            Fault::ModelNotLoaded.code(),
            Fault::InferenceError.code(),
            Fault::DeadlineExceeded.code(),
            Fault::InputDeviceRemoved.code(),
            Fault::OutputDeviceRemoved.code(),
            Fault::EngineShutdown.code(),
            Fault::InvalidModelOutput.code(),
            Fault::QueueOverflow.code(),
            Fault::QueueUnderflow.code(),
        ];
        let set: std::collections::HashSet<_> = codes.iter().collect();
        assert_eq!(set.len(), codes.len());
    }
}
