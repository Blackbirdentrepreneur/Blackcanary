// IPC protocol v1 — TypeScript mirror of crates/bc-ipc (spec §10).
// Keep in sync with the Rust definitions; the native side is authoritative
// and re-validates everything.

export const PROTOCOL_VERSION = 1 as const;

export type ProtectionState = "stopped" | "starting" | "active" | "degraded" | "failed";

export type DestinationVerification =
  | "verified"
  | "ready_but_not_selected"
  | "unverified"
  | "not_protected";

export interface EngineStatus {
  state: ProtectionState;
  destination_verification: DestinationVerification;
  physical_input_id: string | null;
  virtual_output_available: boolean;
  voice_preset_id: string | null;
  measured_latency_ms: number | null;
  model_loaded: boolean;
  last_error_code: string | null;
}

export interface VoicePreset {
  id: string;
  display_name: string;
  model_id: string;
}

/** Commands a browser extension is allowed to send (strict subset). */
export type ExtensionCommand =
  | { command: "get_status"; payload: Record<string, never> }
  | { command: "list_voice_presets"; payload: Record<string, never> }
  | { command: "select_voice_preset"; payload: { preset_id: string } }
  | { command: "start_protection"; payload: Record<string, never> }
  | { command: "stop_protection"; payload: Record<string, never> }
  | { command: "get_diagnostics"; payload: Record<string, never> }
  | { command: "open_settings"; payload: Record<string, never> };

export type Request = { protocol_version: typeof PROTOCOL_VERSION; request_id: string } & ExtensionCommand;

export type ErrorCode =
  | "REQUEST_TOO_LARGE"
  | "MALFORMED_REQUEST"
  | "UNSUPPORTED_PROTOCOL_VERSION"
  | "UNKNOWN_COMMAND"
  | "INVALID_ARGUMENT"
  | "NOT_PERMITTED"
  | "ENGINE_NOT_READY"
  | "DEVICE_NOT_FOUND"
  | "PRESET_NOT_FOUND"
  | "INTERNAL";

export type Response<T = unknown> =
  | { protocol_version: number; request_id: string; ok: true; payload: T }
  | { protocol_version: number; request_id: string; ok: false; error: { code: ErrorCode; message: string } };

export function makeRequest(cmd: ExtensionCommand): Request {
  return { protocol_version: PROTOCOL_VERSION, request_id: crypto.randomUUID(), ...cmd };
}

/** UI badge state (spec §2.4). Never "protected" from engine state alone. */
export type BadgeState = "protected_verified" | "ready_select_mic" | "unverified" | "not_protected" | "not_detected";

export function badgeFor(status: EngineStatus | null): BadgeState {
  if (!status) return "not_detected";
  switch (status.destination_verification) {
    case "verified":
      return "protected_verified";
    case "ready_but_not_selected":
      return "ready_select_mic";
    case "unverified":
      return "unverified";
    case "not_protected":
      return "not_protected";
  }
}

export const BADGE_LABEL: Record<BadgeState, string> = {
  protected_verified: "Protected (verified)",
  ready_select_mic: "Ready — select Black Canary microphone",
  unverified: "Unverified",
  not_protected: "Not protected",
  not_detected: "Black Canary not detected",
};
