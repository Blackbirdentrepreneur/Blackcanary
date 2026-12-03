"""Test corpus manifest (spec §5.3).

The corpus is a CSV describing consented recordings. Audio itself lives
outside git (see datasets/README.md). Columns:

    utt_id, speaker_id, path, transcript, language, condition, mic, consent_ref

- language: "en" or "es" (extend as needed)
- condition: free tag, e.g. clean | noisy | fast | emotional | long
- consent_ref: licence/consent record (e.g. "LibriSpeech CC-BY-4.0" or an
  internal consent form id). Rows without it are rejected.
"""

from __future__ import annotations

import csv
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

REQUIRED = ["utt_id", "speaker_id", "path", "transcript", "language", "condition", "mic", "consent_ref"]


@dataclass(frozen=True)
class Utterance:
    utt_id: str
    speaker_id: str
    path: Path
    transcript: str
    language: str
    condition: str
    mic: str
    consent_ref: str


class CorpusError(ValueError):
    pass


def load_corpus(csv_path: Path, check_files: bool = True) -> list[Utterance]:
    csv_path = Path(csv_path)
    base = csv_path.parent
    rows: list[Utterance] = []
    with csv_path.open(newline="", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        missing = [c for c in REQUIRED if c not in (reader.fieldnames or [])]
        if missing:
            raise CorpusError(f"missing columns: {missing}")
        seen: set[str] = set()
        for i, r in enumerate(reader, start=2):
            if any(not (r.get(c) or "").strip() for c in REQUIRED):
                raise CorpusError(f"line {i}: empty required field")
            if r["utt_id"] in seen:
                raise CorpusError(f"line {i}: duplicate utt_id {r['utt_id']}")
            seen.add(r["utt_id"])
            p = Path(r["path"])
            if not p.is_absolute():
                p = base / p
            if check_files and not p.exists():
                raise CorpusError(f"line {i}: file not found: {p}")
            rows.append(
                Utterance(
                    utt_id=r["utt_id"],
                    speaker_id=r["speaker_id"],
                    path=p,
                    transcript=r["transcript"],
                    language=r["language"],
                    condition=r["condition"],
                    mic=r["mic"],
                    consent_ref=r["consent_ref"],
                )
            )
    return rows


def coverage_report(utts: list[Utterance]) -> dict:
    """Checks the spec's coverage requirements and returns warnings."""
    speakers = {u.speaker_id for u in utts}
    langs = Counter(u.language for u in utts)
    conds = Counter(u.condition for u in utts)
    mics = {u.mic for u in utts}
    per_spk = Counter(u.speaker_id for u in utts)
    warnings = []
    for lang in ("en", "es"):
        if langs.get(lang, 0) == 0:
            warnings.append(f"no '{lang}' utterances (spec requires English and Spanish)")
    if len(speakers) < 10:
        warnings.append(f"only {len(speakers)} speakers; EER estimates will be very noisy (aim for 40+)")
    if len(mics) < 2:
        warnings.append("only one microphone type")
    for c in ("clean", "noisy"):
        if conds.get(c, 0) == 0:
            warnings.append(f"no '{c}' condition")
    if per_spk and min(per_spk.values()) < 2:
        warnings.append("some speakers have <2 utterances; they cannot form target trials")
    return {
        "utterances": len(utts),
        "speakers": len(speakers),
        "languages": dict(langs),
        "conditions": dict(conds),
        "mics": sorted(mics),
        "warnings": warnings,
    }
