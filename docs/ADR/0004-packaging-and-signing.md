# ADR-0004: Packaging, signing and model distribution

Status: Proposed
Date: 2026-12-02

## Decision (draft)

- Distribute outside the Mac App Store first: a HAL plug-in and a native
  messaging host need to install outside the app bundle.
- Developer ID–signed and notarized `.pkg` installs: the app, the engine
  (inside the bundle), the HAL plug-in in `/Library/Audio/Plug-Ins/HAL/`,
  and the Chrome native host manifest in
  `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/`.
- Uninstaller removes all of these and restarts `coreaudiod`.
- Safari extension ships inside the app (Phase 6).
- Models: signed manifest + detached signature (Ed25519 proposed; the
  public key is compiled into the engine). Model updates are user-visible.
  Until this lands, `bc_model_manifest::RejectAll` is the only verifier.

## Open questions

- Who holds the Apple Developer ID account, and where signing keys live.
- Whether to use Tauri's updater or a separate signed update channel for
  the engine and plug-in.
