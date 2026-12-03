"""Calibration baselines. EVALUATION ONLY — these never ship.

- ``identity``: returns the input unchanged. Gives the privacy floor
  (EER of original speech) and the intelligibility ceiling for the
  corpus/ASR combination. It exists so every metric has a reference point.
- ``pitch_shift``: naive resampling pitch shift. Demonstrates that a
  perceptually different voice can still be linkable (spec §5.3 note) —
  the spec explicitly rules this out as the product transform.
"""

from __future__ import annotations

import numpy as np

from .base import Candidate, LicenseRecord, StreamingSpec


class Identity(Candidate):
    name = "identity"
    evaluation_only = True
    license = LicenseRecord("n/a", "n/a", None, "calibration baseline; never ships")

    @property
    def streaming(self) -> StreamingSpec:
        return StreamingSpec(sample_rate=16_000, chunk_samples=320)

    def load(self) -> None: ...

    def reset(self) -> None: ...

    def process_chunk(self, chunk: np.ndarray) -> np.ndarray:
        return chunk.astype(np.float32, copy=True)


class PitchShift(Candidate):
    """Crude chunk-wise pitch/formant shift by resampling. Intentionally naive."""

    name = "pitch_shift"
    evaluation_only = True
    license = LicenseRecord("n/a", "n/a", None, "calibration baseline; never ships")
    ratio = 1.25

    @property
    def streaming(self) -> StreamingSpec:
        return StreamingSpec(sample_rate=16_000, chunk_samples=1_600)

    def load(self) -> None: ...

    def reset(self) -> None: ...

    def process_chunk(self, chunk: np.ndarray) -> np.ndarray:
        n = len(chunk)
        src = np.arange(n) * self.ratio
        src = src[src < n - 1]
        y = np.interp(src, np.arange(n), chunk).astype(np.float32)
        # Tile to keep duration (introduces artefacts; fine for a baseline).
        reps = int(np.ceil(n / max(len(y), 1)))
        return np.tile(y, reps)[:n]
