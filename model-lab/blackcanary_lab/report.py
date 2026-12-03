"""Markdown report from results.json."""

from __future__ import annotations

from pathlib import Path


def _fmt(v, pct=False):
    if v is None:
        return "—"
    if isinstance(v, float):
        return f"{v * 100:.1f}%" if pct else f"{v:.1f}"
    return str(v)


def render(results: dict) -> str:
    hw = results.get("hardware", {})
    lines = [
        "# Black Canary — Phase 1 model benchmark",
        "",
        f"Hardware: {hw.get('chip') or hw.get('processor')} · {hw.get('mem_gb', '?')} GB · {hw.get('platform')}",
        f"Corpus: {results['corpus']['utterances']} utterances, {results['corpus']['speakers']} speakers, "
        f"languages {results['corpus']['languages']}",
        f"Trials: {results['trials']['total']} ({results['trials']['target']} target)",
        "",
    ]
    if results["corpus"]["warnings"]:
        lines += ["**Corpus warnings:**", *[f"- {w}" for w in results["corpus"]["warnings"]], ""]
    lines += [
        "Reference EER on original speech (lower = SV system works): "
        + ", ".join(f"{k} {_fmt(v, True)}" for k, v in results["reference_eer_original"].items()),
        "",
        "## Summary",
        "",
        "| Candidate | Licence OK? | WER | EER ignorant | EER lazy-informed | Est. latency (ms) | RTF | Latency gate |",
        "|---|---|---|---|---|---|---|---|",
    ]
    for c in results["candidates"]:
        if "error" in c:
            lines.append(f"| {c['candidate']} | — | — | — | — | — | — | ERROR: {c['error']} |")
            continue
        lic = c["license"]["commercial_ok"]
        lic_s = "eval only" if c["evaluation_only"] else {True: "yes", False: "**no**", None: "unknown"}[lic]
        wer_s = ", ".join(f"{k} {_fmt(v, True)}" for k, v in (c.get("wer") or {}).items()) or "—"
        priv = c.get("privacy", {})
        ign = ", ".join(f"{k} {_fmt(v['eer_ignorant'], True)}" for k, v in priv.items()) or "—"
        lazy = ", ".join(f"{k} {_fmt(v['eer_lazy_informed'], True)}" for k, v in priv.items()) or "—"
        lat = c.get("latency") or {}
        lines.append(
            f"| {c['candidate']} | {lic_s} | {wer_s} | {ign} | {lazy} | "
            f"{_fmt(lat.get('est_end_to_end_ms'))} | {_fmt(lat.get('rtf'))} | {c.get('latency_gate', '—')} |"
        )
    lines += [
        "",
        "Higher EER = better privacy (50% = chance). EER is not a privacy guarantee (spec §5.3).",
        "Latency is a screening estimate (algorithmic + p95 compute + device buffers); "
        "the loopback test is authoritative.",
    ]
    return "\n".join(lines) + "\n"


def write_report(results: dict, path: Path) -> None:
    Path(path).write_text(render(results), encoding="utf-8")
