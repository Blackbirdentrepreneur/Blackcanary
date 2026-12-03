# Cross-component tests

Unit tests live next to the code (`cargo test --workspace`,
`model-lab/tests`). This tree is for tests that span components:

| Folder        | What goes here                                              | Phase |
|---------------|-------------------------------------------------------------|-------|
| `integration/`| mic → engine → virtual mic; Chrome/Safari selection (§12.2) | 3–6   |
| `privacy/`    | network capture, log/disk scans, crash → silence (§12.3)    | 2–7   |
| `latency/`    | loopback latency, 30/60-minute drift and memory runs        | 1–3   |
| `fixtures/`   | synthetic test signals only — never real voice recordings   | —     |

Real speech for model evaluation stays outside git (see
`model-lab/datasets/README.md`).
