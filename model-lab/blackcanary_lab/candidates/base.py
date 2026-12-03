"""Candidate adapter interface.

Every candidate wraps an upstream research repo cloned into
``candidates/<name>/repo`` (gitignored). Adapters must:

- run fully offline after weights are downloaded once;
- use a *synthetic or consented* target voice, never the source speaker
  (spec §2.3, §5.2.5);
- implement ``stream`` with the model's real streaming path when one
  exists, so latency numbers reflect live use.
"""

from __future__ import annotations

from abc import ABC, abstractmethod
from dataclasses import dataclass, field
from pathlib import Path
from typing import Iterator

import numpy as np


@dataclass(frozen=True)
class LicenseRecord:
    code: str
    weights: str
    commercial_ok: bool | None  # None = unknown / needs legal review
    notes: str = ""
    sources: tuple[str, ...] = field(default_factory=tuple)


@dataclass(frozen=True)
class StreamingSpec:
    sample_rate: int
    chunk_samples: int
    lookahead_samples: int = 0

    @property
    def algorithmic_latency_ms(self) -> float:
        return 1000.0 * (self.chunk_samples + self.lookahead_samples) / self.sample_rate


class Candidate(ABC):
    name: str = "abstract"
    license: LicenseRecord
    #: True only for calibration baselines that must never ship.
    evaluation_only: bool = False

    def __init__(self, repo_dir: Path | None, device: str = "cpu", target: Path | None = None):
        self.repo_dir = repo_dir
        self.device = device
        self.target = target

    @property
    @abstractmethod
    def streaming(self) -> StreamingSpec: ...

    @abstractmethod
    def load(self) -> None:
        """Load weights. Must not require network after first download."""

    @abstractmethod
    def reset(self) -> None:
        """Start a new session with the configured synthetic target."""

    @abstractmethod
    def process_chunk(self, chunk: np.ndarray) -> np.ndarray:
        """One streaming step at ``streaming.sample_rate``. Returns whatever
        audio the model emits for this step (may be empty early on)."""

    def flush(self) -> np.ndarray:
        """Emit any audio held back by lookahead at end of utterance."""
        return np.zeros(0, dtype=np.float32)

    def convert(self, audio: np.ndarray) -> np.ndarray:
        """Whole-utterance conversion via the streaming path."""
        from ..audio import chunks

        self.reset()
        out = [self.process_chunk(c) for c in chunks(audio, self.streaming.chunk_samples)]
        out.append(self.flush())
        y = np.concatenate([o for o in out if o.size]) if any(o.size for o in out) else np.zeros(0, np.float32)
        return y[: len(audio)] if len(y) >= len(audio) else y

    def stream(self, audio: np.ndarray) -> Iterator[np.ndarray]:
        from ..audio import chunks

        for c in chunks(audio, self.streaming.chunk_samples):
            yield self.process_chunk(c)
