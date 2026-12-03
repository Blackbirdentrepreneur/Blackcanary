# Architecture

Source of truth: *Black Canary Technical Implementation Specification v1.0*
(26 Nov 2026). This file describes what exists in the repo and how it maps
to the spec.

## Principle

The native engine and the virtual microphone are the privacy boundary.
Browser extensions are control surfaces. If anything is uncertain, the
virtual microphone outputs silence.

```
physical mic ─▶ bc-audio-capture ─▶ ring ─▶ EngineRunner ─▶ FailClosedGate ─▶ bc-audio-output ─▶ HAL plug-in ─▶ "Black Canary Microphone"
                                           (model adapter)        ▲
                                                                  │ only Active passes audio
                                                   bc-privacy-controller
desktop UI (Tauri) ──Unix socket──▶ engine IPC (bc-ipc) ◀──native host── Chrome ext
                                                         ◀──app bridge── Safari ext
```

## Processes (spec §3.2)

| Process | Where | Status |
|---|---|---|
| `blackcanary-engine` | `crates/bc-engine` | Skeleton; refuses to start without an approved model |
| `blackcanary-app` (Tauri UI) | `apps/desktop` | Shell; reports truthful "not protected" |
| HAL plug-in | `platform/macos/audio-server-driver` | Phase 3 |
| Chrome native host | `apps/extensions/chrome/native-host` | Manifest template; binary in Phase 5 |
| Safari bridge | `apps/extensions/safari` | Phase 6 |

## Crates

| Crate | Responsibility | State |
|---|---|---|
| `bc-privacy-controller` | Fail-closed state machine (§11.3) | Implemented + tested |
| `bc-audio-pipeline` | Bounded ring, frame validation, output gate | Implemented + tested; resampler pending model sample rate |
| `bc-anonymizer` | Engine trait (§10.5) + `EngineRunner` enforcing fail-closed rules | Implemented + tested with a fake engine |
| `bc-ipc` | Protocol v1 types, envelope, allowlist, validation | Implemented + tests (not compiled in the scaffold environment — run `cargo test`) |
| `bc-model-manifest` | Manifest schema, checksum, licence gate, signature hook | Implemented + tests (same note); default verifier rejects everything |
| `bc-audio-capture` | Capture backend trait, downmix | Trait only; Core Audio backend in Phase 2 |
| `bc-audio-output` | Shared-ring header + driver silence rule | Rule implemented + tested; transport in Phase 3 |
| `bc-device-manager` | Device list rules (virtual mic never offered as input) | Rules + tests; backend in Phase 2 |
| `bc-engine` | Binary wiring | Skeleton |

Crates on the audio path have **no third-party dependencies**, which keeps
them easy to audit.

## Key decisions

See `docs/ADR/`. Open decisions are marked *Proposed*.
