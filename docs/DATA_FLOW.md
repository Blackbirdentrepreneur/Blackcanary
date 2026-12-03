# Data flow (spec §11.1)

| Data | Where it exists | Persisted? | Leaves device via Black Canary? |
|---|---|---|---|
| Raw mic audio | Capture ring buffer (RAM) | Never | Never |
| Intermediate frames | Engine RAM, transient | Never | Never |
| Original-speaker embeddings | None by design (models must not need one) | Never | Never |
| Transformed audio | Output gate → shared ring → virtual mic | Never by default | Only to the app the **user** selects it in |
| Synthetic preset config | Local settings | Yes | Never |
| Transcripts | Not produced | — | — |
| Diagnostics | Counters only (no audio, no text) | Optional, local | Only with future opt-in |
| Model artifacts | `~/Library/Application Support/Black Canary/models` | Yes | Downloaded from a verified endpoint only |

## Boundary statement for users

Black Canary changes your voice on this device before apps receive it.
The apps you use still receive your words and the transformed audio, and
may store, transcribe or train on them under their own policies.

## Model lab

The lab processes consented corpus audio locally for evaluation. It keeps
embeddings in memory only and writes converted audio only with
`--keep-audio`. Lab audio and results are gitignored.
