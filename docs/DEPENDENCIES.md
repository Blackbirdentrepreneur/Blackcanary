# Dependency and licence inventory

Every dependency is recorded with version and licence (spec §15). Rust
deps are also policed by `cargo deny` (`deny.toml`).

## Shipped in the app (proposed; lock versions when first built)

| Component | Dependency | Version | Licence |
|---|---|---|---|
| bc-ipc, bc-model-manifest | serde, serde_json | 1.x | MIT OR Apache-2.0 |
| bc-model-manifest | sha2 | 0.10 | MIT OR Apache-2.0 |
| bc-model-manifest | hex | 0.4 | MIT OR Apache-2.0 |
| desktop | tauri, tauri-build | 2.x | MIT OR Apache-2.0 |
| desktop UI | react, react-dom | 18.x | MIT |
| desktop UI | @tauri-apps/api | 2.x | MIT OR Apache-2.0 |

Audio-path crates (`bc-privacy-controller`, `bc-audio-pipeline`,
`bc-anonymizer`, `bc-audio-capture`, `bc-audio-output`,
`bc-device-manager`) have no third-party dependencies.

## Build / dev only

| Tool | Licence |
|---|---|
| TypeScript, Vite, @vitejs/plugin-react, Prettier | Apache-2.0 / MIT |
| @types/chrome, @types/react | MIT |
| cargo-deny | MIT OR Apache-2.0 |

## Model lab (research only, never shipped)

| Package | Licence |
|---|---|
| numpy, scipy, psutil, pytest | BSD / BSD / BSD / MIT |
| soundfile | BSD-3-Clause (libsndfile LGPL-2.1) |
| torch, torchaudio | BSD-3-Clause |
| openai-whisper | MIT |
| speechbrain | Apache-2.0 (ECAPA VoxCeleb weights: check model card) |
| transformers | Apache-2.0 (WavLM SV weights: check model card) |
| onnxruntime | MIT |

Candidate models: see `docs/MODEL_EVALUATION.md` (none cleared).
