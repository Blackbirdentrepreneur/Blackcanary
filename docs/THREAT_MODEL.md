# Threat model (spec §11.4)

## Assets

1. The user's vocal identity in live microphone audio.
2. Raw microphone audio (must never leave the device via Black Canary, be
   stored, or reach the virtual microphone).
3. Integrity of model artifacts.
4. Control of the engine (start/stop, input selection, preset).

## In scope

| Threat | Mitigation | Where |
|---|---|---|
| Engine fault lets raw voice through | Gate only opens in `Active`; any fault → silence; runner zeroes output before every block; runner never copies input to output; driver outputs silence if producer inactive or stale | `bc-privacy-controller`, `bc-audio-pipeline::gate`, `bc-anonymizer::runner`, `bc-audio-output` |
| Silent auto-recovery after failure | No transition from `Failed` to `Active` without user start + full revalidation | `bc-privacy-controller` tests |
| Malicious web page controls the app | Content scripts can't use native messaging; service worker accepts only its own pages; host allowlists the official extension ID; engine re-validates; extensions can't select the physical mic | `apps/extensions/chrome`, `bc-ipc::allowed_for` |
| Malformed or oversized IPC messages | 4 KiB limit, version check, unknown commands/fields rejected, ids restricted to `[A-Za-z0-9_.:-]`, no paths or audio in any command | `bc-ipc::parse_request` |
| Model tampering / swap | Signed manifest, SHA-256 check, artifact name can't contain paths, unknown manifest fields rejected, licence approval flag | `bc-model-manifest` |
| Raw audio in logs, crash reports, temp files | No logging in callbacks; no audio types in diagnostics; CI blocks committing audio; privacy test suite (§12.3) in Phase 2+ | `bc-ipc::Diagnostics`, CI |
| Network exfiltration | No network crates in engine crates (CI grep guard); traffic capture test in §12.3 | CI `privacy-guards` |
| Speaker leakage through the model | Phase 1 gate: two independent SV systems, two attack scenarios | `model-lab` |
| Misleading "Protected" status | Engine can only report `Unverified` or `ReadyButNotSelected` unless a platform signal confirms the destination input | `bc-ipc::EngineStatus::derive_verification` |

## Out of scope for MVP (spec §11.4)

Malware with OS privileges; compromised mic hardware; destination apps
bypassing the selected mic; identity from words, accounts, video or
context; any guarantee that a transformed voice can never be re-identified.

## Open items

- Socket peer-credential check (`getpeereid`) for the desktop UI — Phase 2.
- Signing scheme for manifests — ADR-0004.
- Driver ↔ engine shared memory permissions — ADR-0002, Phase 3.
