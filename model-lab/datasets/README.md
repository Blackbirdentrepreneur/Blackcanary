# Test corpus

Audio never goes into git. Keep it under `model-lab/datasets/` locally
(gitignored) and describe it in `corpus.csv` (format:
`corpus.example.csv`, rules in `blackcanary_lab/corpus.py`).

## Requirements (spec §5.3)

- English **and** Spanish speakers; several accents and speaking styles.
- Short and long utterances; quiet and noisy rooms; at least two mic types.
- Fast speech, pauses, interruptions, emotional speech.
- Aim for 40+ speakers with 5+ utterances each so EER confidence intervals
  are meaningful.
- Every row needs a `consent_ref`.

## Suggested sources

Public corpora released for research with speaker consent (check each
licence before use):

- LibriSpeech `test-clean` / `test-other` (English, CC BY 4.0)
- Multilingual LibriSpeech, Spanish split (CC BY 4.0)
- VCTK (English accents, CC BY 4.0)
- Mozilla Common Voice (en, es; CC0) — varied mics and noise

Plus your own recordings for the conditions public corpora miss (laptop
mic in a café, headset, emotional speech). Each person recorded must sign
a consent form that covers voice-anonymization research; store the form id
in `consent_ref`.
