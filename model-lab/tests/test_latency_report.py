import numpy as np

from blackcanary_lab.candidates import REGISTRY
from blackcanary_lab.candidates.baselines import Identity
from blackcanary_lab.latency import gate, run_streaming_latency
from blackcanary_lab.report import render


class FakeClock:
    """Each process_chunk 'takes' a fixed time."""

    def __init__(self, step_s: float):
        self.t = 0.0
        self.step = step_s
        self.calls = 0

    def __call__(self):
        self.calls += 1
        if self.calls % 2 == 0:  # end of a chunk
            self.t += self.step
        return self.t


def test_identity_roundtrip_preserves_audio():
    c = Identity(None)
    x = np.random.default_rng(0).normal(size=16_000).astype(np.float32)
    y = c.convert(x)
    assert np.allclose(x, y[: len(x)])


def test_latency_math_with_fake_clock():
    c = Identity(None)  # 20 ms chunks at 16 kHz
    audio = np.zeros(16_000, dtype=np.float32)  # 50 chunks
    rep = run_streaming_latency(c, audio, device_buffer_ms=10, warmup_chunks=0, sample_resources=False, clock=FakeClock(0.005))
    assert rep.chunks == 50
    assert abs(rep.compute_ms_p95 - 5.0) < 1e-6
    assert abs(rep.algorithmic_ms - 20.0) < 1e-6
    assert abs(rep.est_end_to_end_ms - (20 + 5 + 20)) < 1e-6
    assert abs(rep.rtf - 0.25) < 1e-6
    assert rep.deadline_misses == 0
    assert gate(rep) == "PASS"


def test_not_realtime_fails_gate():
    c = Identity(None)
    audio = np.zeros(16_000, dtype=np.float32)
    rep = run_streaming_latency(c, audio, warmup_chunks=0, sample_resources=False, clock=FakeClock(0.05))
    assert rep.deadline_misses == rep.chunks
    assert gate(rep).startswith("FAIL")


def test_registry_has_spec_candidates_and_licences():
    for name in ("tvtsyn", "streamvoiceanon", "seed_vc"):
        assert name in REGISTRY
        lic = REGISTRY[name].license
        assert lic.code and lic.weights and lic.sources
    assert REGISTRY["identity"].evaluation_only
    assert REGISTRY["tvtsyn"].license.commercial_ok is False


def test_report_renders_errors_and_results():
    results = {
        "hardware": {"chip": "Apple M2", "mem_gb": 16, "platform": "macOS"},
        "corpus": {"utterances": 10, "speakers": 2, "languages": {"en": 10}, "warnings": ["only 2 speakers"]},
        "trials": {"total": 20, "target": 8},
        "reference_eer_original": {"ecapa": 0.02},
        "candidates": [
            {"candidate": "tvtsyn", "error": "RuntimeError: clone repo"},
            {
                "candidate": "identity",
                "evaluation_only": True,
                "license": {"commercial_ok": None},
                "wer": {"en": 0.05},
                "privacy": {"ecapa": {"eer_ignorant": 0.02, "eer_lazy_informed": 0.02}},
                "latency": {"est_end_to_end_ms": 40.0, "rtf": 0.01},
                "latency_gate": "PASS",
            },
        ],
    }
    md = render(results)
    assert "ERROR: RuntimeError" in md
    assert "| identity | eval only | en 5.0%" in md
