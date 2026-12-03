"""Independent speaker-verification systems (spec §5.3: "test multiple
independent speaker-recognition models").

- ``ecapa``: SpeechBrain ECAPA-TDNN trained on VoxCeleb (Apache-2.0).
- ``wavlm``: microsoft/wavlm-base-plus-sv x-vector head (transformers).

They use different architectures and features, so agreement between them
is more meaningful than either alone. Embeddings are computed in memory
and are never written to disk (spec §2.3 applies to the lab too).
"""

from __future__ import annotations

import numpy as np


class EcapaSV:
    name = "ecapa"

    def __init__(self, device: str = "cpu"):
        import torch
        from speechbrain.inference.speaker import EncoderClassifier  # lazy

        self._torch = torch
        self._m = EncoderClassifier.from_hparams(
            source="speechbrain/spkrec-ecapa-voxceleb", run_opts={"device": device}
        )

    def embed(self, audio_16k: np.ndarray) -> np.ndarray:
        with self._torch.no_grad():
            x = self._torch.from_numpy(audio_16k.astype(np.float32)).unsqueeze(0)
            e = self._m.encode_batch(x).squeeze().cpu().numpy()
        return e


class WavLMSV:
    name = "wavlm"

    def __init__(self, device: str = "cpu"):
        import torch
        from transformers import AutoFeatureExtractor, WavLMForXVector  # lazy

        self._torch = torch
        self._device = device
        self._fe = AutoFeatureExtractor.from_pretrained("microsoft/wavlm-base-plus-sv")
        self._m = WavLMForXVector.from_pretrained("microsoft/wavlm-base-plus-sv").to(device).eval()

    def embed(self, audio_16k: np.ndarray) -> np.ndarray:
        inputs = self._fe(audio_16k, sampling_rate=16_000, return_tensors="pt").to(self._device)
        with self._torch.no_grad():
            e = self._m(**inputs).embeddings.squeeze().cpu().numpy()
        return e


SV_SYSTEMS = {"ecapa": EcapaSV, "wavlm": WavLMSV}
