# ADR-0005: Monorepo and tooling

Status: Accepted
Date: 2026-12-02

- One repo, layout per spec §14: Cargo workspace (`crates/`), pnpm workspace
  (`apps/`), Python model lab (`model-lab/`), platform code (`platform/`).
- The Tauri crate is excluded from the Cargo workspace so core CI doesn't
  build WebKit bindings; it has its own CI job.
- CI: rustfmt, clippy `-D warnings`, tests on Apple Silicon runners;
  `cargo deny` licence policy (copyleft denied by default); TypeScript
  typecheck; model-lab unit tests; privacy guards (no audio/weights
  committed, no network crates in engine crates).
- Audio, weights and embeddings are gitignored repo-wide.
- `main` stays buildable; work happens on branches with PRs.
