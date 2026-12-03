#!/usr/bin/env python3
"""Phase 1 benchmark runner.

Example (on the target Mac, inside model-lab/.venv):

    python run_benchmark.py \
        --corpus datasets/corpus.csv \
        --candidates identity pitch_shift tvtsyn streamvoiceanon seed_vc \
        --target targets/synthetic_target_01.wav \
        --sv ecapa wavlm \
        --out results/$(date +%Y%m%d-%H%M)

Writes ``results.json`` and ``report.md``. Converted audio is kept in
memory only unless ``--keep-audio`` is passed (for listening tests).
"""

from __future__ import annotations

import argparse
import json
import platform
import sys
import time
import traceback
from pathlib import Path

import numpy as np

from blackcanary_lab.audio import load, resample, save
from blackcanary_lab.candidates import REGISTRY
from blackcanary_lab.corpus import coverage_report, load_corpus
from blackcanary_lab.latency import gate, run_streaming_latency
from blackcanary_lab.metrics import cosine, eer, wer
from blackcanary_lab.report import write_report
from blackcanary_lab.trials import make_trials

HERE = Path(__file__).resolve().parent


def hardware_info() -> dict:
    info = {
        "platform": platform.platform(),
        "machine": platform.machine(),
        "processor": platform.processor(),
        "python": sys.version.split()[0],
    }
    try:
        import subprocess

        info["chip"] = subprocess.run(
            ["sysctl", "-n", "machdep.cpu.brand_string"], capture_output=True, text=True
        ).stdout.strip()
        info["mem_gb"] = round(
            int(subprocess.run(["sysctl", "-n", "hw.memsize"], capture_output=True, text=True).stdout) / 2**30
        )
    except Exception:  # noqa: BLE001
        pass
    return info


def evaluate_candidate(name, args, utts, originals, asr, sv_systems, orig_embs, trials) -> dict:
    cls = REGISTRY[name]
    repo = HERE / "candidates" / name / "repo"
    cand = cls(repo_dir=repo if repo.exists() else None, device=args.device, target=args.target)
    res: dict = {
        "candidate": name,
        "evaluation_only": cand.evaluation_only,
        "license": cand.license.__dict__,
    }
    t0 = time.time()
    cand.load()
    res["load_s"] = round(time.time() - t0, 2)

    # --- Latency (in-process streaming path, if the candidate has one).
    try:
        sr = cand.streaming.sample_rate
        long_audio = np.concatenate([resample(originals[u.utt_id], 16_000, sr) for u in utts[:20]])
        rep = run_streaming_latency(cand, long_audio)
        res["latency"] = rep.as_dict()
        res["latency_gate"] = gate(rep)
    except NotImplementedError as e:
        res["latency"] = None
        res["latency_gate"] = f"NOT MEASURED in-process: {e}"

    # --- Convert every utterance.
    converted: dict[str, np.ndarray] = {}
    for u in utts:
        x = resample(originals[u.utt_id], 16_000, cand.streaming.sample_rate)
        y = cand.convert(x)
        y16 = resample(y, cand.streaming.sample_rate, 16_000)
        converted[u.utt_id] = y16
        if args.keep_audio:
            save(args.out / "audio" / name / f"{u.utt_id}.wav", y16, 16_000)

    # --- Intelligibility.
    if asr is not None:
        by_lang: dict[str, tuple[list, list]] = {}
        for u in utts:
            refs, hyps = by_lang.setdefault(u.language, ([], []))
            refs.append(u.transcript)
            hyps.append(asr.transcribe(converted[u.utt_id], u.language))
        res["wer"] = {lang: round(wer(r, h), 4) for lang, (r, h) in by_lang.items()}

    # --- Privacy: multiple independent SV systems, two attack scenarios.
    res["privacy"] = {}
    for sv_name, sv in sv_systems.items():
        anon = {k: sv.embed(v) for k, v in converted.items()}
        orig = orig_embs[sv_name]
        out = {}
        for scenario, enroll in (("ignorant", orig), ("lazy_informed", anon)):
            scores = [cosine(enroll[t.enroll_utt], anon[t.test_utt]) for t in trials]
            labels = [t.target for t in trials]
            out[f"eer_{scenario}"] = round(eer(scores, labels).eer, 4)
        # Same-utterance leakage: similarity of each converted utterance to its own original.
        out["mean_self_similarity"] = round(float(np.mean([cosine(orig[k], anon[k]) for k in anon])), 4)
        res["privacy"][sv_name] = out
    return res


def main() -> int:
    p = argparse.ArgumentParser()
    p.add_argument("--corpus", type=Path, required=True)
    p.add_argument("--candidates", nargs="+", default=["identity", "pitch_shift"])
    p.add_argument("--target", type=Path, help="synthetic or consented target voice wav")
    p.add_argument("--sv", nargs="+", default=["ecapa", "wavlm"])
    p.add_argument("--asr", default="small", help="whisper model, or 'none'")
    p.add_argument("--device", default="cpu", help="cpu | mps | cuda")
    p.add_argument("--out", type=Path, default=HERE / "results" / time.strftime("%Y%m%d-%H%M%S"))
    p.add_argument("--keep-audio", action="store_true")
    args = p.parse_args()

    args.out.mkdir(parents=True, exist_ok=True)
    utts = load_corpus(args.corpus)
    cov = coverage_report(utts)
    for w in cov["warnings"]:
        print(f"[corpus warning] {w}", file=sys.stderr)

    originals = {u.utt_id: load(u.path, sr=16_000)[0] for u in utts}
    trials = make_trials(utts)

    asr = None
    if args.asr != "none":
        from blackcanary_lab.asr import WhisperASR

        asr = WhisperASR(args.asr, device="cpu" if args.device == "mps" else args.device)

    from blackcanary_lab.speaker import SV_SYSTEMS

    sv_systems = {n: SV_SYSTEMS[n](device=args.device) for n in args.sv}
    orig_embs = {n: {k: s.embed(v) for k, v in originals.items()} for n, s in sv_systems.items()}

    # Reference: original-vs-original EER per SV system (privacy floor).
    reference = {}
    for n in sv_systems:
        scores = [cosine(orig_embs[n][t.enroll_utt], orig_embs[n][t.test_utt]) for t in trials]
        reference[n] = round(eer(scores, [t.target for t in trials]).eer, 4)

    results = {
        "hardware": hardware_info(),
        "corpus": cov,
        "trials": {"total": len(trials), "target": sum(t.target for t in trials)},
        "reference_eer_original": reference,
        "candidates": [],
    }
    for name in args.candidates:
        print(f"== {name}", file=sys.stderr)
        try:
            results["candidates"].append(
                evaluate_candidate(name, args, utts, originals, asr, sv_systems, orig_embs, trials)
            )
        except Exception as e:  # noqa: BLE001 — record and continue
            results["candidates"].append(
                {"candidate": name, "error": f"{type(e).__name__}: {e}", "trace": traceback.format_exc()}
            )
        (args.out / "results.json").write_text(json.dumps(results, indent=2))

    write_report(results, args.out / "report.md")
    print(f"Wrote {args.out / 'report.md'}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
