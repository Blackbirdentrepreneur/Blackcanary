# Safari Web Extension (Phase 6)

Not started. Safari Web Extensions ship inside a macOS containing app and
must be created from an Xcode project (Safari Web Extension target), so this
folder will hold that project once Phase 6 begins.

Plan (spec §8.3):

- Reuse the popup UI and `../shared/protocol.ts` types.
- Messaging path: extension JS → `browser.runtime.sendNativeMessage` →
  `SafariWebExtensionHandler` (Swift) in the containing app → engine IPC
  socket. The Chrome native-messaging host cannot be reused as-is.
- Respect the sandbox: talk to the engine through an app-group container
  or XPC, decided in an ADR during Phase 6.
- Same command allowlist as Chrome; the engine enforces it regardless.

References:
- https://developer.apple.com/documentation/safariservices/messaging-between-the-app-and-javascript-in-a-safari-web-extension
- https://developer.apple.com/documentation/safariservices/messaging-between-a-webpage-and-your-safari-web-extension
