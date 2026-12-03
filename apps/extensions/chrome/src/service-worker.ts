// Service worker: the only component that talks to the native host
// (native messaging is not available to content scripts). Spec §8.2.
//
// - Accepts messages only from this extension's own pages.
// - Forwards only allowlisted commands; the native host validates again.
// - Never carries audio.

import { makeRequest, type ExtensionCommand, type Response } from "../../shared/protocol";

export const NATIVE_HOST = "cc.black_bird.blackcanary";

const ALLOWED = new Set<ExtensionCommand["command"]>([
  "get_status",
  "list_voice_presets",
  "select_voice_preset",
  "start_protection",
  "stop_protection",
  "get_diagnostics",
  "open_settings",
]);

const PRESET_ID = /^[A-Za-z0-9_.:-]{1,256}$/;

export function isAllowedCommand(msg: unknown): msg is ExtensionCommand {
  if (typeof msg !== "object" || msg === null) return false;
  const m = msg as { command?: unknown; payload?: unknown };
  if (typeof m.command !== "string" || !ALLOWED.has(m.command as ExtensionCommand["command"])) return false;
  if (typeof m.payload !== "object" || m.payload === null) return false;
  const keys = Object.keys(m.payload);
  if (m.command === "select_voice_preset") {
    const p = m.payload as { preset_id?: unknown };
    return keys.length === 1 && typeof p.preset_id === "string" && PRESET_ID.test(p.preset_id);
  }
  return keys.length === 0;
}

function sendNative(cmd: ExtensionCommand): Promise<Response> {
  return new Promise((resolve) => {
    chrome.runtime.sendNativeMessage(NATIVE_HOST, makeRequest(cmd), (response?: Response) => {
      if (chrome.runtime.lastError || !response) {
        resolve({
          protocol_version: 1,
          request_id: "",
          ok: false,
          error: { code: "ENGINE_NOT_READY", message: "Black Canary desktop app not detected." },
        });
        return;
      }
      resolve(response);
    });
  });
}

chrome.runtime.onMessage.addListener((msg, sender, sendResponse) => {
  // Only our own extension pages (popup), never web pages or other extensions.
  if (sender.id !== chrome.runtime.id || sender.tab !== undefined) return false;
  if (!isAllowedCommand(msg)) {
    sendResponse({ ok: false, error: { code: "NOT_PERMITTED", message: "Command not allowed." } });
    return false;
  }
  void sendNative(msg).then(sendResponse);
  return true; // async response
});
