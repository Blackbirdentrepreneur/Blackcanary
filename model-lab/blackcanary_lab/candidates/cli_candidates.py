"""Candidates evaluated through their upstream command-line scripts.

For these the lab measures quality (WER, EER) on files produced by the
upstream *simulated streaming* path, and latency from the upstream
real-time tooling plus our own timing of the subprocess. Per-chunk
in-process latency comes later if a candidate survives the licence gate.

Argument names come from each project's README; verify them against the
cloned repo before running (they change between releases).
"""

from __future__ import annotations

import subprocess
import sys
import tempfile
import time
from pathlib import Path

import numpy as np

from ..audio import load, save
from .base import Candidate, LicenseRecord, StreamingSpec


class CliCandidate(Candidate):
    """Converts whole files via a subprocess. ``process_chunk`` is not
    supported; use ``convert``."""

    script: str = ""
    sr: int = 16_000

    @property
    def streaming(self) -> StreamingSpec:
        return StreamingSpec(sample_rate=self.sr, chunk_samples=self.sr // 10)

    def load(self) -> None:
        if self.repo_dir is None or not (self.repo_dir / self.script).exists():
            raise RuntimeError(f"clone the upstream repo so that {self.script} exists under {self.repo_dir}")
        if self.target is None:
            raise RuntimeError(f"{self.name} needs a synthetic/consented target voice (--target)")

    def reset(self) -> None: ...

    def process_chunk(self, chunk: np.ndarray) -> np.ndarray:
        raise NotImplementedError("CLI candidates are evaluated per file; see module docstring")

    def command(self, src: Path, out_dir: Path) -> list[str]:
        raise NotImplementedError

    @property
    def python(self) -> str:
        """The candidate's own venv (candidates/<name>/.venv) if present, so
        conflicting upstream dependencies stay isolated."""
        if self.repo_dir is not None:
            venv_py = self.repo_dir.parent / ".venv" / "bin" / "python"
            if venv_py.exists():
                return str(venv_py)
        return sys.executable

    def convert(self, audio: np.ndarray) -> np.ndarray:
        with tempfile.TemporaryDirectory() as td:
            src = Path(td) / "src.wav"
            out_dir = Path(td) / "out"
            out_dir.mkdir()
            save(src, audio, self.sr)
            t0 = time.perf_counter()
            subprocess.run(self.command(src, out_dir), cwd=self.repo_dir, check=True)
            self.last_wall_s = time.perf_counter() - t0
            outs = sorted(out_dir.rglob("*.wav"))
            if not outs:
                raise RuntimeError(f"{self.name}: no output produced")
            y, _ = load(outs[0], sr=self.sr)
            return y


class StreamVoiceAnon(CliCandidate):
    """StreamVoiceAnon (ICASSP 2026; Kuzmin, Liu, Lee, Chng).

    Upstream: https://github.com/Plachtaa/StreamVoiceAnon, weights
    https://huggingface.co/Plachta/StreamVoiceAnon

    LICENCE: the HF weights repo is labelled MIT, but it bundles components
    that appear to come from projects with non-commercial licences
    (Firefly-GAN generator from Fish-Speech; a Spark speaker encoder).
    Code licence not yet confirmed. Treat as research-only until reviewed.
    Upstream notes macOS support is still incomplete.
    """

    name = "streamvoiceanon"
    script = "evaluations/infer_arvc.py"
    sr = 16_000  # TODO: confirm output sample rate from config
    license = LicenseRecord(
        code="UNCONFIRMED",
        weights="MIT (repo label) — bundles possibly CC-BY-NC-SA components",
        commercial_ok=None,
        notes="Check provenance of firefly-gan-vq-fsq-8x1024-21hz-generator.pth and spark_speaker_encoder.pth",
        sources=(
            "https://huggingface.co/Plachta/StreamVoiceAnon",
            "https://huggingface.co/fishaudio/fish-speech-1.5",
            "https://huggingface.co/SparkAudio/Spark-TTS-0.5B",
        ),
    )

    def command(self, src: Path, out_dir: Path) -> list[str]:
        return [
            self.python,
            self.script,
            "--src_path", str(src),
            "--ref_path", str(self.target),
            "--out_dir", str(out_dir),
            "--simulate_streaming",
            "--decode_chunk_frames", "1",
            "--delay", "2",
        ]


class SeedVC(CliCandidate):
    """Seed-VC (Plachta). Baseline only.

    LICENCE: GPL-3.0 for code; the HF weights card was changed from MIT to
    GPL-3.0. GPL-3.0 can be combined with this AGPL-3.0 project, but it
    would not work for a proprietary build. Upstream repo reported archived (spec §5.1).
    """

    name = "seed_vc"
    script = "inference.py"
    sr = 22_050
    license = LicenseRecord(
        code="GPL-3.0",
        weights="GPL-3.0 (HF card)",
        commercial_ok=None,
        notes="GPL-3.0: compatible with Black Canary's AGPL-3.0; still needs review. Zero-shot VC, not an anonymizer by design.",
        sources=("https://huggingface.co/Plachta/Seed-VC",),
    )

    def command(self, src: Path, out_dir: Path) -> list[str]:
        return [
            self.python,
            self.script,
            "--source", str(src),
            "--target", str(self.target),
            "--output", str(out_dir),
            "--diffusion-steps", "10",
            "--fp16", "False",
        ]
