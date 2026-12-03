# Model evaluation and selection (Phase 1)

Status: **open — no model selected.** Research as of 2 December 2026.

## Gate (spec §5.2, §13 Phase 1 exit)

A model can be selected only if it passes **all** of these:

1. Streams with bounded latency: < 400 ms end-to-end on the target Mac
   (goal < 250 ms), RTF < 1, no recurring deadline misses.
2. Intelligibility: WER ≤ 5% absolute on the clean corpus if achievable;
   report per language (en, es).
3. Privacy: material EER increase over the `identity` baseline on **two
   independent** SV systems, in both ignorant and lazy-informed scenarios.
4. Stable synthetic identity within a session; no source-speaker reference.
5. Runs fully offline on Apple Silicon.
6. **Code and weights licences compatible with AGPL-3.0 and commercial
   use**, confirmed separately, including every bundled sub-model.

Perceived voice difference alone is not a pass.

## Candidates found

| Candidate | What it is | Code licence | Weights licence | Commercial use | Notes |
|---|---|---|---|---|---|
| **TVTSyn** (ICLR 2026, Texas A&M) | Streaming VC + anonymization; paper reports < 80 ms GPU latency | CC BY-NC 4.0 | CC BY-NC 4.0 | **No** | 16 kHz; ONNX path with 100 ms chunks; needs a target voice clip. Same lab as DarkStream and PHONOS. |
| **StreamVoiceAnon** (ICASSP 2026, NTU) | Purpose-built streaming anonymizer (neural codec + causal LM); ~180 ms latency reported; the follow-up "+" variant reports 49% EER / 5.8% WER | Not confirmed | HF repo labelled MIT | **Unknown — likely blocked** | Weights repo bundles `firefly-gan-vq-fsq-8x1024-21hz-generator.pth` (the Fish-Speech vocoder; Fish-Speech 1.5 weights are CC BY-NC-SA 4.0) and `spark_speaker_encoder.pth` (Spark-TTS weights are CC BY-NC-SA 4.0). The MIT label may not cover these. Upstream says macOS support is incomplete. |
| **Seed-VC** | Zero-shot VC with a real-time mode | GPL-3.0 | GPL-3.0 (HF card changed from MIT) | Yes under AGPL-3.0 (not for proprietary) | Archived upstream (per spec). Not an anonymizer by design. Baseline only. |
| **DarkStream** (2025, Texas A&M) | Streaming anonymizer; near-50% EER, WER within 9% | No public code found | — | — | Contact authors. |
| **StreamVoiceAnon+** (2026) | Emotion-preserving variant of the above | Anonymous link only | — | — | Watch for release. |

Sources: TVTSyn model card (huggingface.co/warisqr007/TVTSyn); StreamVoiceAnon
weights (huggingface.co/Plachta/StreamVoiceAnon); Fish-Speech 1.5 and
Spark-TTS model cards; Seed-VC HF card history; arXiv 2602.09389,
2601.13948, 2603.06079, 2509.04667. Re-check before deciding: licences
change.

## What this means

Black Canary is licensed **AGPL-3.0** (the repo's LICENSE), so the test
is "can this code and these weights be distributed under or alongside
AGPL-3.0, including in paid offerings?", not "can it go into a proprietary build?".

| Candidate | Fit with AGPL-3.0 |
|---|---|
| TVTSyn | **No.** CC BY-NC bars commercial use, and AGPL can't remove that restriction. |
| Seed-VC | **Compatible on licence** (GPL-3.0 code and weights can be combined with AGPL-3.0). Weak on product fit: it's a voice-cloning model, not an anonymizer, and the repo is archived. |
| StreamVoiceAnon | **Unknown.** It depends on the bundled vocoder and speaker encoder. If they're CC BY-NC-SA, then no. |

**No candidate is both licence-clear and built for anonymization.**
Options, roughly fastest first:

1. **Benchmark Seed-VC seriously** as the licence-compatible fallback,
   with a synthetic target and anonymization-style settings. If its EER and
   latency on a Mac are acceptable, it unblocks Phase 2 (all other
   requirements still apply).
2. **Ask Texas A&M** (TVTSyn/DarkStream) for a licence compatible with
   AGPL distribution. Closest fit to the spec.
3. **Ask the StreamVoiceAnon authors** to confirm the code licence and the
   provenance of the bundled weights, or swap those parts for
   permissively licensed equivalents and retrain.
4. **Train our own** streaming anonymizer on permissive data and components.

Legal review is still required before shipping anything (spec §16.3).

## Not yet covered

- Human naturalness (MOS) listening test.
- Semi-informed attacker (SV retrained on anonymized speech).
- Core ML / ONNX Runtime CoreML-EP export of the chosen model, with
  operator coverage recorded (spec §5.5).
- Thermal behaviour over 60-minute runs.
