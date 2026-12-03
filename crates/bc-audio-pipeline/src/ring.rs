//! Bounded, preallocated sample ring buffer.
//!
//! This single-threaded version defines the overflow/underflow contract and
//! is used for tests and the inference worker's internal staging. The
//! lock-free SPSC variant used between the audio callback and the inference
//! worker must preserve exactly the same semantics (see ADR-0003).
//!
//! Policy:
//! - **Overflow** (producer faster than consumer): the *oldest* samples are
//!   dropped so latency cannot grow without bound. The caller is told how
//!   many were dropped and must report a fault if this exceeds tolerance.
//! - **Underflow** (consumer faster than producer): missing samples are
//!   filled with silence, never with stale or raw audio.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PushResult {
    pub written: usize,
    pub dropped_oldest: usize,
}

#[derive(Debug)]
pub struct SampleRing {
    buf: Box<[f32]>,
    head: usize, // next read index
    len: usize,
}

impl SampleRing {
    /// Allocates once. `capacity` must be > 0.
    pub fn with_capacity(capacity: usize) -> Self {
        assert!(capacity > 0, "ring capacity must be > 0");
        Self {
            buf: vec![0.0; capacity].into_boxed_slice(),
            head: 0,
            len: 0,
        }
    }

    pub fn capacity(&self) -> usize {
        self.buf.len()
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Discard all buffered audio (e.g. on fault or session reset).
    pub fn clear(&mut self) {
        self.head = 0;
        self.len = 0;
        self.buf.iter_mut().for_each(|s| *s = 0.0);
    }

    /// Push samples; on overflow drop the oldest. No allocation.
    pub fn push(&mut self, samples: &[f32]) -> PushResult {
        let cap = self.capacity();
        // If the input alone exceeds capacity, only its newest `cap` samples
        // can survive.
        let skip = samples.len().saturating_sub(cap);
        let incoming = &samples[skip..];
        let overflow = (self.len + incoming.len()).saturating_sub(cap);
        if overflow > 0 {
            self.head = (self.head + overflow) % cap;
            self.len -= overflow;
        }
        for &s in incoming {
            let idx = (self.head + self.len) % cap;
            self.buf[idx] = s;
            self.len += 1;
        }
        PushResult {
            written: incoming.len(),
            dropped_oldest: overflow + skip,
        }
    }

    /// Fill `out` completely. Returns how many samples were real; the rest
    /// are zero (silence). No allocation.
    pub fn pop_into(&mut self, out: &mut [f32]) -> usize {
        let cap = self.capacity();
        let n = out.len().min(self.len);
        for slot in out.iter_mut().take(n) {
            *slot = self.buf[self.head];
            self.head = (self.head + 1) % cap;
        }
        self.len -= n;
        out[n..].iter_mut().for_each(|s| *s = 0.0);
        n
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn fifo_order() {
        let mut r = SampleRing::with_capacity(8);
        r.push(&[1.0, 2.0, 3.0]);
        let mut out = [0.0; 3];
        assert_eq!(r.pop_into(&mut out), 3);
        assert_eq!(out, [1.0, 2.0, 3.0]);
        assert!(r.is_empty());
    }

    #[test]
    fn underflow_fills_silence() {
        let mut r = SampleRing::with_capacity(8);
        r.push(&[0.5, 0.5]);
        let mut out = [9.0; 5];
        assert_eq!(r.pop_into(&mut out), 2);
        assert_eq!(out, [0.5, 0.5, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn overflow_drops_oldest_and_bounds_latency() {
        let mut r = SampleRing::with_capacity(4);
        r.push(&[1.0, 2.0, 3.0]);
        let res = r.push(&[4.0, 5.0, 6.0]);
        assert_eq!(res.dropped_oldest, 2);
        assert_eq!(r.len(), 4);
        let mut out = [0.0; 4];
        r.pop_into(&mut out);
        assert_eq!(out, [3.0, 4.0, 5.0, 6.0]);
    }

    #[test]
    fn oversized_push_keeps_newest() {
        let mut r = SampleRing::with_capacity(3);
        let res = r.push(&[1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(res.written, 3);
        assert_eq!(res.dropped_oldest, 2);
        let mut out = [0.0; 3];
        r.pop_into(&mut out);
        assert_eq!(out, [3.0, 4.0, 5.0]);
    }

    #[test]
    fn length_never_exceeds_capacity_under_sustained_overflow() {
        let mut r = SampleRing::with_capacity(16);
        for i in 0..1000 {
            r.push(&[i as f32; 7]);
            assert!(r.len() <= 16);
        }
    }

    #[test]
    fn wraparound() {
        let mut r = SampleRing::with_capacity(4);
        let mut out = [0.0; 3];
        r.push(&[1.0, 2.0, 3.0]);
        r.pop_into(&mut out);
        r.push(&[4.0, 5.0, 6.0]);
        r.pop_into(&mut out);
        assert_eq!(out, [4.0, 5.0, 6.0]);
    }

    #[test]
    fn clear_zeroes_and_empties() {
        let mut r = SampleRing::with_capacity(4);
        r.push(&[1.0, 2.0]);
        r.clear();
        let mut out = [7.0; 2];
        assert_eq!(r.pop_into(&mut out), 0);
        assert_eq!(out, [0.0, 0.0]);
    }
}
