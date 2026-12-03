# macOS virtual microphone — Audio Server Driver Plug-in (Phase 3)

Not started. This folder will hold the Core Audio Audio Server Plug-in
(HAL plug-in) that publishes **Black Canary Microphone**.

Starting point: Apple's sample
[Creating an Audio Server Driver Plug-in](https://developer.apple.com/documentation/coreaudio/creating-an-audio-server-driver-plug-in).
Per Apple's AudioDriverKit docs, AudioDriverKit targets physical hardware;
virtual devices should use an Audio Server Plug-in (ADR-0002).

Phase 3 gate (spec §6.3), before any UI work:

1. Registers the virtual input device.
2. Visible in Audio MIDI Setup and System Settings → Sound → Input.
3. Accepts generated test audio from a small native producer process.
4. Emits silence when no producer is connected.
5. Handles producer disconnect/reconnect.
6. Passes 30-minute continuity tests.

Hard rules:

- The plug-in never opens the physical microphone.
- The IO callback does no allocation, locking, logging or IPC round-trips:
  it reads from a preallocated shared ring (layout in
  `crates/bc-audio-output`), and outputs silence when the header is
  invalid, the producer is inactive, or the heartbeat is stale
  (`driver_should_output_silence`).
- Device UID is stable: `cc.black-bird.blackcanary.virtualmic`.
- Installed to `/Library/Audio/Plug-Ins/HAL/`, signed and notarized; no SIP
  changes required.
