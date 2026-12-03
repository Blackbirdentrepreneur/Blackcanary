"""TVTSyn (ICLR 2026, Texas A&M PSI lab).

Upstream: https://github.com/PSI-TAMU/TVTSyn, weights
https://huggingface.co/warisqr007/TVTSyn

LICENCE: code and weights are CC BY-NC 4.0 (non-commercial) per the model
card. Usable as a research baseline only. Shipping it would need a
commercial licence from the authors.

API below follows the model card (``TVTSyn.from_pretrained``,
``encode_speaker``, ``convert_file``; ONNX backend processes 100 ms chunks
at 16 kHz). Verify method names against the cloned repo; the streaming
method name is not documented on the card and is marked TODO.
"""

from __future__ import annotations

import sys

import numpy as np

from .base import Candidate, LicenseRecord, StreamingSpec


class TVTSyn(Candidate):
    name = "tvtsyn"
    license = LicenseRecord(
        code="CC-BY-NC-4.0",
        weights="CC-BY-NC-4.0",
        commercial_ok=False,
        notes="Non-commercial. SpeechBrain speaker models keep their own licences.",
        sources=("https://huggingface.co/warisqr007/TVTSyn",),
    )

    @property
    def streaming(self) -> StreamingSpec:
        # 100 ms chunks at 16 kHz per the model card (ONNX path).
        return StreamingSpec(sample_rate=16_000, chunk_samples=1_600)

    def load(self) -> None:
        if self.repo_dir is None:
            raise RuntimeError("clone PSI-TAMU/TVTSyn into candidates/tvtsyn/repo")
        sys.path.insert(0, str(self.repo_dir))
        from tvtsyn_inference import TVTSyn as _TVTSyn  # type: ignore

        backend = "onnx" if self.device == "cpu" else "pytorch"
        self._model = _TVTSyn.from_pretrained("warisqr007/TVTSyn", backend=backend)
        if self.target is None:
            raise RuntimeError("TVTSyn needs a synthetic/consented target voice (--target)")
        self._speaker = self._model.encode_speaker(str(self.target))

    def reset(self) -> None:
        # TODO: confirm the streaming-state reset API in the repo.
        self._state = None

    def process_chunk(self, chunk: np.ndarray) -> np.ndarray:
        # TODO: replace with the repo's chunk-level streaming call once
        # confirmed. Until then fall back to per-chunk file-free conversion
        # if the API exposes it; otherwise raise so results are not faked.
        fn = getattr(self._model, "convert_chunk", None)
        if fn is None:
            raise NotImplementedError(
                "TVTSyn streaming call not wired yet: inspect tvtsyn_inference for the chunk API"
            )
        out, self._state = fn(chunk, self._speaker, state=self._state)
        return np.asarray(out, dtype=np.float32)
