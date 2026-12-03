# Model lab — Phase 1 feasibility spike

Research harness for choosing the anonymization model (spec §5, Phase 1).
Nothing in this folder ships in the app.

What it measures per candidate, on **your target Mac**:

| Dimension | How |
|---|---|
| Intelligibility | Whisper ASR → corpus WER, per language |
| Speaker leakage | EER from **two independent** SV systems (SpeechBrain ECAPA, WavLM x-vector), in two attack scenarios: *ignorant* (enroll original, test anonymized) and *lazy-informed* (enroll anonymized, test anonymized) |
| Embedding leakage | mean cosine similarity between each utterance and its own conversion |
| Latency | per-chunk compute p50/p95/p99, deadline misses, RTF, estimated end-to-end (algorithmic + p95 compute + device buffers) |
| Compute | peak RSS, mean CPU % (psutil) |

Calibration baselines (`identity`, `pitch_shift`) give the reference points:
`identity` shows how well the SV systems recognise people with no
protection; `pitch_shift` shows that sounding different isn't the same as
being unlinkable.

## Run it on the Mac

```bash
cd ~/Projects/Blackcanary/model-lab
python3.11 -m venv .venv && source .venv/bin/activate
pip install -r requirements.txt
python -m pytest -q tests            # metric unit tests, no models needed

# 1. Build the corpus (see datasets/README.md), then:
cp datasets/corpus.example.csv datasets/corpus.csv   # edit to point at your files

# 2. Put a synthetic or consented target voice in targets/ (see candidates/README.md)

# 3. Calibration run (no candidate repos needed)
python run_benchmark.py --corpus datasets/corpus.csv \
  --candidates identity pitch_shift --device mps

# 4. Clone candidates (candidates/README.md), then the full bake-off
python run_benchmark.py --corpus datasets/corpus.csv \
  --candidates identity pitch_shift tvtsyn streamvoiceanon seed_vc \
  --target targets/synthetic_target_01.wav --device mps --keep-audio
```

Results land in `results/<timestamp>/` (`results.json`, `report.md`, and
converted audio if `--keep-audio` for the listening test). `results/` is
gitignored; copy the `report.md` into `reports/` when you want to keep it.

Run the full bake-off on each hardware tier you plan to support (e.g.
base M1 8 GB and a recent M-series), plugged in and on battery.

## Known gaps (tracked in docs/MODEL_EVALUATION.md)

- TVTSyn's chunk-level streaming call is not wired yet; the adapter raises
  until it is, so no fake latency is reported.
- StreamVoiceAnon and Seed-VC run through their CLI scripts, so in-process
  per-chunk latency isn't measured for them yet; record their real-time
  tool's figures by hand.
- Human naturalness (MOS) is a separate listening test using
  `--keep-audio` output.
- Semi-informed attacks (an SV model retrained on anonymized speech) are
  not implemented.
