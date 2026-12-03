"""Speaker-verification trial construction for anonymization attacks
(VoicePrivacy-style, spec §5.3 "known-attacker scenarios").

Scenarios
---------
- ``ignorant``: attacker enrolls with ORIGINAL speech, tests ANONYMIZED
  speech. Measures whether the transformed voice still matches the person.
- ``lazy_informed``: attacker knows the system and preset; enrolls with
  ANONYMIZED speech of the speaker, tests ANONYMIZED speech. Measures
  linkability *between* anonymized sessions.
- ``original``: baseline, ORIGINAL vs ORIGINAL (should give low EER).

Semi-informed attacks (ASV retrained on anonymized data) need a training
run and are listed as future work in docs/MODEL_EVALUATION.md.
"""

from __future__ import annotations

import itertools
import random
from dataclasses import dataclass

from .corpus import Utterance


@dataclass(frozen=True)
class Trial:
    enroll_utt: str
    test_utt: str
    target: int  # 1 same speaker, 0 different


def make_trials(utts: list[Utterance], max_nontarget_per_utt: int = 20, seed: int = 0) -> list[Trial]:
    """All same-speaker pairs (enroll != test) plus sampled different-speaker
    pairs. Deterministic for a given seed."""
    rng = random.Random(seed)
    by_spk: dict[str, list[Utterance]] = {}
    for u in utts:
        by_spk.setdefault(u.speaker_id, []).append(u)
    trials: list[Trial] = []
    for spk, us in by_spk.items():
        for a, b in itertools.permutations(us, 2):
            trials.append(Trial(a.utt_id, b.utt_id, 1))
    for u in utts:
        others = [o for o in utts if o.speaker_id != u.speaker_id]
        for o in rng.sample(others, min(max_nontarget_per_utt, len(others))):
            trials.append(Trial(u.utt_id, o.utt_id, 0))
    return trials
