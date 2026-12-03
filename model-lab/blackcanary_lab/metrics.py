"""Evaluation metrics (spec §5.3). Pure numpy so they are unit-testable
without any model installed."""

from __future__ import annotations

import re
import unicodedata
from dataclasses import dataclass
from typing import Sequence

import numpy as np

# ---------------------------------------------------------------- WER


_PUNCT = re.compile(r"[^\w\s']", flags=re.UNICODE)


def normalize_text(text: str) -> str:
    """Lower-case, strip accents-insensitive punctuation, collapse spaces.
    Accents are kept (Spanish needs them); only punctuation is removed."""
    text = unicodedata.normalize("NFC", text).lower()
    text = _PUNCT.sub(" ", text)
    return " ".join(text.split())


def edit_distance(ref: Sequence[str], hyp: Sequence[str]) -> int:
    """Levenshtein distance over tokens."""
    prev = list(range(len(hyp) + 1))
    for i, r in enumerate(ref, start=1):
        cur = [i] + [0] * len(hyp)
        for j, h in enumerate(hyp, start=1):
            cur[j] = min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (r != h))
        prev = cur
    return prev[-1]


def wer(refs: Sequence[str], hyps: Sequence[str]) -> float:
    """Corpus-level WER: total edits / total reference words."""
    if len(refs) != len(hyps):
        raise ValueError("refs and hyps must have the same length")
    edits = 0
    words = 0
    for r, h in zip(refs, hyps):
        rt = normalize_text(r).split()
        ht = normalize_text(h).split()
        edits += edit_distance(rt, ht)
        words += len(rt)
    if words == 0:
        raise ValueError("no reference words")
    return edits / words


# ---------------------------------------------------------------- EER


@dataclass(frozen=True)
class EerResult:
    eer: float
    threshold: float


def eer(scores: Sequence[float], labels: Sequence[int]) -> EerResult:
    """Equal error rate for verification trials.

    `labels` is 1 for target (same speaker) and 0 for non-target trials.
    Higher score = more likely same speaker. For anonymization, a *higher*
    EER is better privacy (50% = chance).
    """
    s = np.asarray(scores, dtype=np.float64)
    y = np.asarray(labels, dtype=np.int64)
    if s.shape != y.shape or s.ndim != 1:
        raise ValueError("scores and labels must be 1-D and equal length")
    n_tar = int((y == 1).sum())
    n_non = int((y == 0).sum())
    if n_tar == 0 or n_non == 0:
        raise ValueError("need both target and non-target trials")

    order = np.argsort(-s, kind="mergesort")
    s_sorted = s[order]
    y_sorted = y[order]
    # Threshold after the k-th highest score: accept top k.
    tp = np.concatenate([[0], np.cumsum(y_sorted == 1)])
    fp = np.concatenate([[0], np.cumsum(y_sorted == 0)])
    frr = 1.0 - tp / n_tar  # misses
    far = fp / n_non  # false alarms
    idx = int(np.argmin(np.abs(frr - far)))
    value = float((frr[idx] + far[idx]) / 2.0)
    if idx == 0:
        thr = float(s_sorted[0]) + 1e-9
    else:
        thr = float(s_sorted[idx - 1])
    return EerResult(eer=value, threshold=thr)


def cosine(a: np.ndarray, b: np.ndarray) -> float:
    a = np.asarray(a, dtype=np.float64).ravel()
    b = np.asarray(b, dtype=np.float64).ravel()
    denom = np.linalg.norm(a) * np.linalg.norm(b)
    if denom == 0:
        return 0.0
    return float(np.dot(a, b) / denom)


# ---------------------------------------------------------------- CIs


def bootstrap_ci(
    values: Sequence[float],
    stat=np.mean,
    n_boot: int = 2000,
    alpha: float = 0.05,
    seed: int = 0,
) -> tuple[float, float, float]:
    """Point estimate and percentile bootstrap CI (spec §12.4: report
    confidence intervals)."""
    v = np.asarray(values, dtype=np.float64)
    if v.size == 0:
        raise ValueError("empty sample")
    rng = np.random.default_rng(seed)
    boots = np.array([stat(rng.choice(v, size=v.size, replace=True)) for _ in range(n_boot)])
    lo, hi = np.quantile(boots, [alpha / 2, 1 - alpha / 2])
    return float(stat(v)), float(lo), float(hi)


def percentiles(values: Sequence[float], qs=(50, 95, 99)) -> dict[str, float]:
    v = np.asarray(values, dtype=np.float64)
    return {f"p{q}": float(np.percentile(v, q)) for q in qs}
