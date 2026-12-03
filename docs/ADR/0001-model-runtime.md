# ADR-0001: Model runtime behind an adapter

Status: Accepted (runtime choice: Proposed, pending Phase 1)
Date: 2026-12-02

## Context

Spec §5.5: PyTorch for research; ONNX Runtime with the CoreML execution
provider preferred on macOS; native Core ML if ONNX export or performance
falls short. No model is selected yet.

## Decision

- The engine talks to models only through `bc_anonymizer::AnonymizationEngine`.
  Engines receive a `VerifiedModel`, produced only after manifest
  verification.
- All engines are driven by `EngineRunner`, which owns fail-closed
  behaviour, so a new runtime cannot weaken it.
- First adapter to build after selection: ONNX Runtime (CoreML EP + CPU
  fallback). Record per-operator provider assignment and fallbacks in the
  model's evaluation report.
- If CoreML EP coverage or latency is poor, add a native Core ML adapter
  (Swift/ObjC shim called from Rust) behind the same trait.

## Consequences

Model choice can change without touching capture, gating or IPC. Variable
frame sizes and lookahead are expressed in `VerifiedModel`, not hard-coded.
