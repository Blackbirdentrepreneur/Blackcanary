//! Model output validation (spec §4.4: invalid model output).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameError {
    /// NaN or ±infinity in the frame.
    NonFinite { index: usize },
    /// Sample magnitude far outside the expected range (model blew up).
    OutOfRange { index: usize },
    /// Frame length differs from what the model contract promised.
    WrongLength { expected: usize, actual: usize },
}

/// Absolute amplitude above which output is treated as malformed. Normal
/// float PCM is within [-1, 1]; a small margin allows for overshoot that a
/// limiter downstream can handle.
pub const MAX_ABS_SAMPLE: f32 = 4.0;

/// Validate a model output frame. Does not allocate.
pub fn validate_frame(frame: &[f32], expected_len: usize) -> Result<(), FrameError> {
    if frame.len() != expected_len {
        return Err(FrameError::WrongLength {
            expected: expected_len,
            actual: frame.len(),
        });
    }
    for (index, &s) in frame.iter().enumerate() {
        if !s.is_finite() {
            return Err(FrameError::NonFinite { index });
        }
        if s.abs() > MAX_ABS_SAMPLE {
            return Err(FrameError::OutOfRange { index });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_normal_audio() {
        assert_eq!(validate_frame(&[0.0, 0.5, -0.9, 1.0], 4), Ok(()));
    }

    #[test]
    fn rejects_nan() {
        assert_eq!(
            validate_frame(&[0.0, f32::NAN], 2),
            Err(FrameError::NonFinite { index: 1 })
        );
    }

    #[test]
    fn rejects_infinity() {
        assert_eq!(
            validate_frame(&[f32::NEG_INFINITY], 1),
            Err(FrameError::NonFinite { index: 0 })
        );
    }

    #[test]
    fn rejects_blown_up_output() {
        assert_eq!(
            validate_frame(&[0.1, 100.0], 2),
            Err(FrameError::OutOfRange { index: 1 })
        );
    }

    #[test]
    fn rejects_wrong_length() {
        assert_eq!(
            validate_frame(&[0.0; 3], 4),
            Err(FrameError::WrongLength {
                expected: 4,
                actual: 3
            })
        );
    }
}
