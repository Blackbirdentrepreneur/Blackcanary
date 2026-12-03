"""ASR backends for intelligibility (WER). Runs locally.

Default: openai-whisper ``small`` (MIT). Use the same ASR model for
original and converted audio so WER differences reflect the conversion.
"""

from __future__ import annotations

import numpy as np


class WhisperASR:
    def __init__(self, model: str = "small", device: str = "cpu"):
        import whisper  # lazy: pip install openai-whisper

        self._m = whisper.load_model(model, device=device)
        self._fp16 = device == "cuda"

    def transcribe(self, audio_16k: np.ndarray, language: str) -> str:
        r = self._m.transcribe(audio_16k.astype(np.float32), language=language, fp16=self._fp16)
        return str(r["text"]).strip()
