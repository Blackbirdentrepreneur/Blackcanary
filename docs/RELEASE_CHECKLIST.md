# Release checklist (macOS MVP, spec §12.5)

- [ ] Signed + notarized app installs and uninstalls cleanly (incl. HAL plug-in, native host manifest, models)
- [ ] "Black Canary Microphone" visible to macOS apps; stable UID
- [ ] Live input transformed locally; intelligible; measurably different identity (attach Phase 1 report)
- [ ] Chrome and Safari can use the virtual mic (manual test log)
- [ ] UI distinguishes Protected (verified) / Ready / Unverified / Not protected
- [ ] Fault injection: every failure in §4.4 produces silence, never passthrough
- [ ] Network capture during conversion: no audio or transcripts to Black Canary infrastructure
- [ ] Disk/log scan: no audio, no temp audio files, no embeddings
- [ ] 60-minute stability: no unbounded latency or memory growth
- [ ] `cargo deny check` clean; JS and Python licence inventory updated (`docs/DEPENDENCIES.md`)
- [ ] Model licence notices bundled; `commercial_use_approved` set only after legal sign-off
- [ ] Product copy reviewed against spec §16 (no "untraceable", no "AI can't train on you")
- [ ] Legal review: privacy policy, biometric/recording laws, voice preset provenance, trademark for "Black Canary"
