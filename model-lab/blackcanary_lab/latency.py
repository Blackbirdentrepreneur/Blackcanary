"""Streaming latency / real-time-factor harness (spec §4.3, §5.3).

What this measures in-process, per candidate:
- per-chunk compute time (p50/p95/p99, max)
- deadline misses: chunks whose compute time exceeded the chunk duration
- real-time factor (total compute / audio duration)
- an *estimate* of end-to-end latency:
      algorithmic (chunk + lookahead) + p95 compute + device buffers

The spec says not to report latency from inference time alone. The
estimate here is a screening number for Phase 1. The authoritative number
comes from the loopback test (tests/latency/LOOPBACK.md) once the virtual
mic exists.
"""

from __future__ import annotations

import time
from dataclasses import asdict, dataclass

import numpy as np

from .metrics import percentiles


@dataclass
class LatencyReport:
    candidate: str
    sample_rate: int
    chunk_ms: float
    algorithmic_ms: float
    compute_ms_p50: float
    compute_ms_p95: float
    compute_ms_p99: float
    compute_ms_max: float
    deadline_misses: int
    chunks: int
    rtf: float
    est_end_to_end_ms: float
    peak_rss_mb: float | None
    cpu_percent_mean: float | None

    def as_dict(self) -> dict:
        return asdict(self)


def run_streaming_latency(
    candidate,
    audio: np.ndarray,
    device_buffer_ms: float = 10.0,
    warmup_chunks: int = 5,
    sample_resources: bool = True,
    clock=time.perf_counter,
) -> LatencyReport:
    spec = candidate.streaming
    chunk_s = spec.chunk_samples / spec.sample_rate
    proc = None
    if sample_resources:
        try:
            import psutil  # optional

            proc = psutil.Process()
            proc.cpu_percent(None)
        except Exception:  # noqa: BLE001
            proc = None

    candidate.reset()
    times: list[float] = []
    rss: list[float] = []
    cpu: list[float] = []
    for i, out in enumerate(_timed(candidate, audio, clock)):
        dt = out
        if i >= warmup_chunks:
            times.append(dt)
        if proc is not None and i % 10 == 0:
            rss.append(proc.memory_info().rss / 1e6)
            cpu.append(proc.cpu_percent(None))
    if not times:
        raise ValueError("audio too short for the warm-up period")

    t = np.array(times)
    pct = percentiles(t * 1000.0)
    algorithmic_ms = spec.algorithmic_latency_ms
    # Input + output device buffers.
    est = algorithmic_ms + pct["p95"] + 2 * device_buffer_ms
    return LatencyReport(
        candidate=candidate.name,
        sample_rate=spec.sample_rate,
        chunk_ms=chunk_s * 1000.0,
        algorithmic_ms=algorithmic_ms,
        compute_ms_p50=pct["p50"],
        compute_ms_p95=pct["p95"],
        compute_ms_p99=pct["p99"],
        compute_ms_max=float(t.max() * 1000.0),
        deadline_misses=int((t > chunk_s).sum()),
        chunks=len(t),
        rtf=float(t.sum() / (len(t) * chunk_s)),
        est_end_to_end_ms=float(est),
        peak_rss_mb=float(max(rss)) if rss else None,
        cpu_percent_mean=float(np.mean(cpu)) if cpu else None,
    )


def _timed(candidate, audio, clock):
    from .audio import chunks

    for c in chunks(audio, candidate.streaming.chunk_samples):
        t0 = clock()
        candidate.process_chunk(c)
        yield clock() - t0


def gate(report: LatencyReport, ceiling_ms: float = 400.0, target_ms: float = 250.0) -> str:
    """Spec §4.3 gates: <400 ms hard ceiling for the prototype, <250 ms goal."""
    if report.rtf >= 1.0 or report.deadline_misses > 0.01 * report.chunks:
        return "FAIL (not real-time)"
    if report.est_end_to_end_ms >= ceiling_ms:
        return f"FAIL (>= {ceiling_ms:.0f} ms)"
    if report.est_end_to_end_ms >= target_ms:
        return f"PASS prototype gate, misses {target_ms:.0f} ms goal"
    return "PASS"
