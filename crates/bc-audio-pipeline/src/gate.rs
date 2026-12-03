//! Final output gate in front of the virtual microphone.
//!
//! The gate is the last line of defence for spec rule "engine failures must
//! result in silence, not passthrough". It only ever sees *anonymizer
//! output*; it has no access to the physical input, so even a logic bug
//! upstream cannot route raw audio through it.
//!
//! When opened it passes audio; when closed it applies a short linear fade
//! (to avoid a click) and then emits exact zeros.

#[derive(Debug, Clone)]
pub struct FailClosedGate {
    open: bool,
    /// Current gain, 0.0..=1.0.
    gain: f32,
    /// Gain decrement per sample while fading out.
    fade_step: f32,
}

impl FailClosedGate {
    /// `fade_samples` is the fade-out length (e.g. 5 ms @ 48 kHz = 240).
    /// The gate starts **closed**.
    pub fn new(fade_samples: usize) -> Self {
        let fade_step = if fade_samples == 0 {
            1.0
        } else {
            1.0 / fade_samples as f32
        };
        Self {
            open: false,
            gain: 0.0,
            fade_step,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Open only when the controller reports `Active` and the frame
    /// validated. Opening is immediate; transformed audio has no click
    /// risk at onset beyond what the model produces.
    pub fn open(&mut self) {
        self.open = true;
        self.gain = 1.0;
    }

    /// Close: fade to silence over `fade_samples`, then zeros.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Close and emit zeros immediately (used when the frame itself is
    /// invalid and must not be played even partially).
    pub fn close_hard(&mut self) {
        self.open = false;
        self.gain = 0.0;
    }

    /// Process in place. No allocation.
    pub fn process(&mut self, frame: &mut [f32]) {
        if self.open {
            return;
        }
        for s in frame.iter_mut() {
            if self.gain > 0.0 {
                self.gain = (self.gain - self.fade_step).max(0.0);
                *s *= self.gain;
            } else {
                *s = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_closed_and_silent() {
        let mut g = FailClosedGate::new(4);
        let mut f = [0.8; 8];
        g.process(&mut f);
        assert!(f.iter().all(|&s| s == 0.0));
    }

    #[test]
    fn open_passes_audio() {
        let mut g = FailClosedGate::new(4);
        g.open();
        let mut f = [0.3; 4];
        g.process(&mut f);
        assert_eq!(f, [0.3; 4]);
    }

    #[test]
    fn close_fades_then_silences() {
        let mut g = FailClosedGate::new(4);
        g.open();
        g.close();
        let mut f = [1.0; 8];
        g.process(&mut f);
        // Monotonically decreasing during fade.
        for w in f[..4].windows(2) {
            assert!(w[1] <= w[0]);
        }
        assert!(f[4..].iter().all(|&s| s == 0.0));
    }

    #[test]
    fn close_hard_is_immediate() {
        let mut g = FailClosedGate::new(1000);
        g.open();
        g.close_hard();
        let mut f = [1.0; 4];
        g.process(&mut f);
        assert_eq!(f, [0.0; 4]);
    }
}
