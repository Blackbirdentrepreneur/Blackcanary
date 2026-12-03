# ADR-0003: Local IPC and real-time threading

Status: Accepted (protocol); Proposed (transport details)
Date: 2026-12-02

## IPC

- Protocol v1 JSON envelopes as in spec §10.2, defined once in `bc-ipc`
  and mirrored in `apps/extensions/shared/protocol.ts`.
- Transport: Unix domain socket in the user's Application Support folder,
  mode 0600, checked with `getpeereid`. No TCP listener anywhere.
- Chrome talks through the native messaging host binary, which relays to
  the socket and identifies itself as `Caller::Extension`. Caller identity
  comes from the transport, never from message content.
- Requests are capped at 4 KiB. That makes sending audio over IPC
  impossible by construction.

## Threads

- Device callback thread: copies samples into a preallocated lock-free
  SPSC ring. No allocation, locks, I/O, logging or model calls.
- Inference worker thread: pulls from the input ring, runs
  `EngineRunner::process_block`, pushes into the output ring.
- Output: the shared ring to the HAL plug-in (ADR-0002).
- The lock-free SPSC ring must keep `SampleRing`'s semantics: drop oldest
  on overflow, silence on underflow. Implement it in-house (small, audited)
  or with a vetted crate such as `rtrb`; decide in Phase 2 and record it here.

## Consequences

The UI can crash without affecting audio. The extension can never reach
audio or the filesystem.
