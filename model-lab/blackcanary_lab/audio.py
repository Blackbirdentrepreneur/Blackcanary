"""Audio I/O helpers. Heavy deps are imported lazily so unit tests run with
numpy only."""

from __future__ import annotations

from math import gcd
from pathlib import Path

import numpy as np


def to_mono(x: np.ndarray) -> np.ndarray:
    x = np.asarray(x, dtype=np.float32)
    if x.ndim == 2:
        x = x.mean(axis=1)
    return x


def resample(x: np.ndarray, sr_in: int, sr_out: int) -> np.ndarray:
    """High-quality polyphase resampling (offline use in the lab only; the
    engine uses a stateful streaming resampler)."""
    if sr_in == sr_out:
        return np.asarray(x, dtype=np.float32)
    from scipy.signal import resample_poly  # lazy

    g = gcd(sr_in, sr_out)
    return resample_poly(x, sr_out // g, sr_in // g).astype(np.float32)


def load(path: Path, sr: int | None = None) -> tuple[np.ndarray, int]:
    import soundfile as sf  # lazy

    x, file_sr = sf.read(str(path), dtype="float32", always_2d=False)
    x = to_mono(x)
    if sr is not None and sr != file_sr:
        x = resample(x, file_sr, sr)
        file_sr = sr
    return x, file_sr


def save(path: Path, x: np.ndarray, sr: int) -> None:
    import soundfile as sf  # lazy

    Path(path).parent.mkdir(parents=True, exist_ok=True)
    sf.write(str(path), np.asarray(x, dtype=np.float32), sr, subtype="FLOAT")


def chunks(x: np.ndarray, size: int):
    """Yield fixed-size chunks; the last one is zero-padded (as a live mic
    stream would deliver full device buffers)."""
    for start in range(0, len(x), size):
        c = x[start : start + size]
        if len(c) < size:
            c = np.pad(c, (0, size - len(c)))
        yield c
