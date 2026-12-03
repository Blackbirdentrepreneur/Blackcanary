# ADR-0002: macOS virtual microphone as an Audio Server Plug-in

Status: Proposed — confirm in the Phase 3 proof of concept
Date: 2026-12-02

## Context

Apple recommends an Audio Server (HAL) Plug-in for virtual devices;
AudioDriverKit targets physical hardware (spec §6.1). The plug-in runs
inside `coreaudiod`, so its IO callback must be real-time safe.

## Decision

- Implement "Black Canary Microphone" as a HAL plug-in based on Apple's
  *Creating an Audio Server Driver Plug-in* sample. Input-only device,
  48 kHz float32 mono first, 44.1 kHz if feasible.
- Engine → driver transport: a preallocated shared-memory ring with a
  versioned header (`bc_audio_output::SharedRingHeader`). The driver reads
  only; no IPC round-trips in the IO callback.
- Driver outputs silence unless the header is valid, `producer_active == 1`
  and the heartbeat is fresh (`driver_should_output_silence`). Unit-tested
  in Rust; the C++ plug-in must implement the same rule and get its own
  test.
- The plug-in never opens any physical device.

## Open questions for the PoC

- How the sandboxed `coreaudiod` maps the shared memory (candidate: a
  POSIX shm object created by the engine with user-only permissions, or a
  mach port handed over at attach). Must be measured, not assumed.
- Clock: the driver's timestamps vs. the engine's publish rate; drift
  handling over 30/60-minute runs.

## Consequences

Works system-wide for any app that lets users pick an input, without SIP
changes. Installation needs admin rights to `/Library/Audio/Plug-Ins/HAL`
and a `coreaudiod` restart.
