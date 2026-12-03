//! Drives an [`AnonymizationEngine`] block by block and enforces the
//! fail-closed rules (spec §4.2, §4.4, §11.3):
//!
//! * output is gated by the privacy controller: only `Active` passes audio;
//! * invalid frames (NaN/inf/out-of-range/wrong length) → hard silence + fault;
//! * engine errors → hard silence + fault;
//! * missed deadlines beyond tolerance → silence + fault;
//! * the input buffer is never written to the output.
//!
//! The runner runs on the inference worker thread, not in the device
//! callback; it hands finished blocks to the output ring.

use crate::{AnonymizationEngine, EngineError};
use bc_audio_pipeline::{validate_frame, FailClosedGate};
use bc_privacy_controller::{Event, Fault, PrivacyController, ProtectionState};

#[derive(Debug, Clone, Copy)]
pub struct RunnerConfig {
    /// Expected samples per block from the engine.
    pub block_size: usize,
    /// Inference deadline per block.
    pub deadline_us: u64,
    /// Consecutive missed deadlines tolerated before faulting.
    pub max_consecutive_misses: u32,
    /// Fade-out length when closing the gate on a soft fault.
    pub fade_samples: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockOutcome {
    /// Transformed audio written.
    Transformed,
    /// Silence written because the controller is not active.
    Silent,
    /// Silence written and a fault raised.
    Faulted(Fault),
}

#[derive(Debug)]
pub struct EngineRunner<E: AnonymizationEngine> {
    engine: E,
    controller: PrivacyController,
    gate: FailClosedGate,
    cfg: RunnerConfig,
    consecutive_misses: u32,
}

impl<E: AnonymizationEngine + std::fmt::Debug> EngineRunner<E> {
    pub fn new(engine: E, cfg: RunnerConfig) -> Self {
        Self {
            engine,
            controller: PrivacyController::new(),
            gate: FailClosedGate::new(cfg.fade_samples),
            cfg,
            consecutive_misses: 0,
        }
    }

    pub fn state(&self) -> ProtectionState {
        self.controller.state()
    }

    pub fn controller(&self) -> &PrivacyController {
        &self.controller
    }

    pub fn engine_mut(&mut self) -> &mut E {
        &mut self.engine
    }

    /// User pressed "Enable protection". Validates the engine by resetting
    /// the session for `preset_id`; only then becomes Active.
    pub fn start(&mut self, preset_id: &str) -> Result<ProtectionState, EngineError> {
        // Ignore transition errors for start-from-active: stop first.
        if self.controller.state() == ProtectionState::Active {
            let _ = self.controller.handle(Event::UserStop);
        }
        let _ = self.controller.handle(Event::UserStart);
        match self.engine.reset_session(preset_id) {
            Ok(()) => {
                let _ = self.controller.handle(Event::ComponentsValidated);
                self.consecutive_misses = 0;
                Ok(self.controller.state())
            }
            Err(e) => {
                self.raise(Fault::ModelNotLoaded, true);
                Err(e)
            }
        }
    }

    pub fn stop(&mut self) {
        let _ = self.controller.handle(Event::UserStop);
        self.gate.close();
    }

    /// External fault (device removed, etc.).
    pub fn fault(&mut self, fault: Fault) {
        self.raise(fault, false);
    }

    fn raise(&mut self, fault: Fault, hard: bool) {
        let _ = self.controller.handle(Event::Fault(fault));
        if hard {
            self.gate.close_hard();
        } else {
            self.gate.close();
        }
        let _ = self.controller.handle(Event::SilenceConfirmed);
    }

    /// Process one block. `output.len()` must equal `cfg.block_size`.
    /// `output` is always fully written (transformed audio or silence).
    pub fn process_block(&mut self, input: &[f32], output: &mut [f32]) -> BlockOutcome {
        // Never let anything previously in `output` (or `input`) leak.
        output.iter_mut().for_each(|s| *s = 0.0);

        if !self.controller.output_allowed() {
            self.gate.close();
            self.gate.process(output);
            return BlockOutcome::Silent;
        }

        let metrics = match self.engine.process(input, output, self.cfg.block_size) {
            Ok(m) => m,
            Err(_) => {
                output.iter_mut().for_each(|s| *s = 0.0);
                self.raise(Fault::InferenceError, true);
                return BlockOutcome::Faulted(Fault::InferenceError);
            }
        };

        if let Err(_e) = validate_frame(output, self.cfg.block_size) {
            output.iter_mut().for_each(|s| *s = 0.0);
            self.raise(Fault::InvalidModelOutput, true);
            return BlockOutcome::Faulted(Fault::InvalidModelOutput);
        }

        if metrics.inference_duration_us > self.cfg.deadline_us {
            self.consecutive_misses += 1;
            if self.consecutive_misses > self.cfg.max_consecutive_misses {
                output.iter_mut().for_each(|s| *s = 0.0);
                self.raise(Fault::DeadlineExceeded, false);
                return BlockOutcome::Faulted(Fault::DeadlineExceeded);
            }
        } else {
            self.consecutive_misses = 0;
        }

        self.gate.open();
        self.gate.process(output);
        BlockOutcome::Transformed
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::{ProcessMetrics, VerifiedModel};

    /// Test double. Produces a fixed synthetic tone that is independent of
    /// the input, so any input value appearing in output is a leak.
    #[derive(Debug, Default)]
    struct FakeEngine {
        mode: Mode,
        duration_us: u64,
    }

    #[derive(Debug, Default, Clone, Copy, PartialEq)]
    enum Mode {
        #[default]
        Ok,
        Error,
        Nan,
        BadPreset,
    }

    const SYNTH: f32 = 0.25;
    const RAW: f32 = 0.9;

    impl AnonymizationEngine for FakeEngine {
        fn load(&mut self, _m: &VerifiedModel) -> Result<(), EngineError> {
            Ok(())
        }
        fn reset_session(&mut self, p: &str) -> Result<(), EngineError> {
            if self.mode == Mode::BadPreset {
                Err(EngineError::UnknownPreset(p.into()))
            } else {
                Ok(())
            }
        }
        fn process(
            &mut self,
            _input: &[f32],
            output: &mut [f32],
            n: usize,
        ) -> Result<ProcessMetrics, EngineError> {
            match self.mode {
                Mode::Error => {
                    // Misbehaving engine scribbles raw-looking data then errors.
                    output.iter_mut().for_each(|s| *s = RAW);
                    Err(EngineError::Inference("boom".into()))
                }
                Mode::Nan => {
                    output.iter_mut().for_each(|s| *s = SYNTH);
                    output[0] = f32::NAN;
                    Ok(ProcessMetrics::default())
                }
                _ => {
                    output.iter_mut().for_each(|s| *s = SYNTH);
                    Ok(ProcessMetrics {
                        inference_duration_us: self.duration_us,
                        produced_samples: n,
                        ..Default::default()
                    })
                }
            }
        }
        fn shutdown(&mut self) {}
    }

    fn cfg() -> RunnerConfig {
        RunnerConfig {
            block_size: 8,
            deadline_us: 10_000,
            max_consecutive_misses: 2,
            fade_samples: 4,
        }
    }

    fn runner(mode: Mode) -> EngineRunner<FakeEngine> {
        EngineRunner::new(
            FakeEngine {
                mode,
                duration_us: 100,
            },
            cfg(),
        )
    }

    const INPUT: [f32; 8] = [RAW; 8];

    fn assert_silent(out: &[f32]) {
        assert!(out.iter().all(|&s| s == 0.0), "expected silence: {out:?}");
    }

    fn assert_no_raw(out: &[f32]) {
        assert!(out.iter().all(|&s| s != RAW), "raw input leaked: {out:?}");
    }

    #[test]
    fn silent_before_start() {
        let mut r = runner(Mode::Ok);
        let mut out = [RAW; 8];
        assert_eq!(r.process_block(&INPUT, &mut out), BlockOutcome::Silent);
        assert_silent(&out);
    }

    #[test]
    fn transforms_when_active() {
        let mut r = runner(Mode::Ok);
        r.start("neutral-low").unwrap();
        let mut out = [0.0; 8];
        assert_eq!(r.process_block(&INPUT, &mut out), BlockOutcome::Transformed);
        assert!(out.iter().all(|&s| s == SYNTH));
    }

    #[test]
    fn engine_error_is_silent_and_never_raw() {
        let mut r = runner(Mode::Error);
        r.start("p").unwrap();
        let mut out = [0.0; 8];
        assert_eq!(
            r.process_block(&INPUT, &mut out),
            BlockOutcome::Faulted(Fault::InferenceError)
        );
        assert_silent(&out);
        assert_no_raw(&out);
        assert_eq!(r.state(), ProtectionState::Failed);
        // Stays silent afterwards.
        r.engine_mut().mode = Mode::Ok;
        assert_eq!(r.process_block(&INPUT, &mut out), BlockOutcome::Silent);
        assert_silent(&out);
    }

    #[test]
    fn nan_output_is_rejected() {
        let mut r = runner(Mode::Nan);
        r.start("p").unwrap();
        let mut out = [0.0; 8];
        assert_eq!(
            r.process_block(&INPUT, &mut out),
            BlockOutcome::Faulted(Fault::InvalidModelOutput)
        );
        assert_silent(&out);
    }

    #[test]
    fn repeated_deadline_misses_fault() {
        let mut r = runner(Mode::Ok);
        r.engine_mut().duration_us = 50_000;
        r.start("p").unwrap();
        let mut out = [0.0; 8];
        // Tolerates `max_consecutive_misses`.
        assert_eq!(r.process_block(&INPUT, &mut out), BlockOutcome::Transformed);
        assert_eq!(r.process_block(&INPUT, &mut out), BlockOutcome::Transformed);
        assert_eq!(
            r.process_block(&INPUT, &mut out),
            BlockOutcome::Faulted(Fault::DeadlineExceeded)
        );
        assert_silent(&out);
        assert!(!r.controller().output_allowed());
    }

    #[test]
    fn external_fault_silences() {
        let mut r = runner(Mode::Ok);
        r.start("p").unwrap();
        r.fault(Fault::InputDeviceRemoved);
        let mut out = [0.0; 8];
        assert_eq!(r.process_block(&INPUT, &mut out), BlockOutcome::Silent);
        assert_no_raw(&out);
    }

    #[test]
    fn bad_preset_does_not_activate() {
        let mut r = runner(Mode::BadPreset);
        assert!(r.start("nope").is_err());
        assert!(!r.controller().output_allowed());
        let mut out = [0.0; 8];
        assert_eq!(r.process_block(&INPUT, &mut out), BlockOutcome::Silent);
    }

    #[test]
    fn recovery_requires_explicit_start() {
        let mut r = runner(Mode::Error);
        r.start("p").unwrap();
        let mut out = [0.0; 8];
        r.process_block(&INPUT, &mut out);
        r.engine_mut().mode = Mode::Ok;
        r.start("p").unwrap();
        assert_eq!(r.process_block(&INPUT, &mut out), BlockOutcome::Transformed);
    }

    #[test]
    fn stop_silences() {
        let mut r = runner(Mode::Ok);
        r.start("p").unwrap();
        r.stop();
        let mut out = [0.0; 8];
        assert_eq!(r.process_block(&INPUT, &mut out), BlockOutcome::Silent);
        assert_no_raw(&out);
    }
}
