# Black Canary

Local-first voice anonymization for macOS. Black Canary turns your
microphone audio into a synthetic voice on your device, then exposes only
the transformed audio as **Black Canary Microphone**.

> Status: Phase 0 (repo + architecture) and Phase 1 (model feasibility
> harness) in progress. No anonymization model has been approved yet, so
> the engine refuses to start protection.

## Layout

```
apps/desktop            Tauri 2 + React UI (shell)
apps/extensions/chrome  Manifest V3 companion extension (shell)
apps/extensions/safari  Phase 6
crates/                 Rust engine crates (fail-closed core implemented)
platform/macos          HAL virtual mic plug-in (Phase 3), installer
model-lab/              Phase 1 benchmark harness (research only)
models/                 Signed manifests (no weights in git)
docs/                   Architecture, threat model, data flow, ADRs, model evaluation
tests/                  Cross-component integration/privacy/latency tests
```

## Build

```bash
# Rust core
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p bc-engine          # prints state; exits 2 (no approved model)

# Web
pnpm install
pnpm -r typecheck
pnpm --filter @blackcanary/chrome-extension build

# Desktop shell
cd apps/desktop && pnpm tauri dev

# Model lab
cd model-lab && python3.11 -m venv .venv && source .venv/bin/activate
pip install -r requirements.txt && python -m pytest -q tests
```

## Non-negotiables (spec §15)

1. Original microphone audio is never sent to Black Canary servers.
2. No cloud inference or fallback.
3. No raw audio storage or logging.
4. The virtual microphone never passes through raw input.
5. Engine failures produce silence, not passthrough.
6. "Verified" only when the destination input is actually verified.
7. No claim that Black Canary prevents transcript use or AI training.
8. No accounts, analytics or remote services in the MVP without approval.
9. No model code or weights until commercial licensing is reviewed.
10. No Windows driver work before the macOS proof of concept passes.

Licensed under AGPL-3.0 (see `LICENSE`). Part of [Blackbird](https://black-bird.cc).
