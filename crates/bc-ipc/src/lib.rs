//! IPC protocol version 1 (spec §10).
//!
//! The same JSON contract is used by the desktop UI (over a Unix domain
//! socket) and by browser extensions (via the native messaging host). The
//! TypeScript mirror lives in `apps/extensions/shared/protocol.ts`; keep
//! them in sync.
//!
//! Security properties enforced by [`parse_request`]:
//! - size limit before parsing;
//! - protocol version check;
//! - unknown fields and unknown commands rejected (`deny_unknown_fields`);
//! - no command carries audio, filesystem paths or model parameters;
//! - per-caller allowlist ([`Caller::Extension`] gets a strict subset).

pub mod types;

pub use types::*;

use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u32 = 1;

/// Max bytes for one request. Native messaging allows far more; we never
/// need it, and refusing large payloads makes "send audio over IPC"
/// impossible by construction.
pub const MAX_REQUEST_BYTES: usize = 4 * 1024;

/// Max length of any identifier (device or preset id).
pub const MAX_ID_LEN: usize = 256;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "command", content = "payload", rename_all = "snake_case")]
pub enum Command {
    GetStatus(Empty),
    ListInputDevices(Empty),
    SelectInputDevice(SelectInputDevice),
    ListVoicePresets(Empty),
    SelectVoicePreset(SelectVoicePreset),
    StartProtection(Empty),
    StopProtection(Empty),
    GetDiagnostics(Empty),
    OpenSettings(Empty),
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Empty {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectInputDevice {
    pub device_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectVoicePreset {
    pub preset_id: String,
}

/// A validated request. Constructed only by [`parse_request`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub protocol_version: u32,
    pub request_id: String,
    pub command: Command,
}

/// Top-level keys allowed in a request envelope.
const ENVELOPE_KEYS: [&str; 4] = ["protocol_version", "request_id", "command", "payload"];

impl Command {
    /// Build a command from its wire name and payload. Payload structs use
    /// `deny_unknown_fields`, so extra keys are rejected.
    fn from_parts(name: &str, payload: serde_json::Value) -> Result<Self, serde_json::Error> {
        use serde_json::from_value as p;
        Ok(match name {
            "get_status" => Command::GetStatus(p(payload)?),
            "list_input_devices" => Command::ListInputDevices(p(payload)?),
            "select_input_device" => Command::SelectInputDevice(p(payload)?),
            "list_voice_presets" => Command::ListVoicePresets(p(payload)?),
            "select_voice_preset" => Command::SelectVoicePreset(p(payload)?),
            "start_protection" => Command::StartProtection(p(payload)?),
            "stop_protection" => Command::StopProtection(p(payload)?),
            "get_diagnostics" => Command::GetDiagnostics(p(payload)?),
            "open_settings" => Command::OpenSettings(p(payload)?),
            _ => {
                return Err(serde::de::Error::custom("unknown command"));
            }
        })
    }
}

/// Who is talking to the engine. Determined by the transport (socket peer
/// credentials / native messaging host), never by the message itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caller {
    DesktopUi,
    Extension,
}

impl Command {
    pub const fn name(&self) -> &'static str {
        match self {
            Command::GetStatus(_) => "get_status",
            Command::ListInputDevices(_) => "list_input_devices",
            Command::SelectInputDevice(_) => "select_input_device",
            Command::ListVoicePresets(_) => "list_voice_presets",
            Command::SelectVoicePreset(_) => "select_voice_preset",
            Command::StartProtection(_) => "start_protection",
            Command::StopProtection(_) => "stop_protection",
            Command::GetDiagnostics(_) => "get_diagnostics",
            Command::OpenSettings(_) => "open_settings",
        }
    }

    /// Spec §10.3: extensions may request status and *approved*
    /// configuration changes only. Selecting a physical microphone requires
    /// user approval in the desktop UI, so it is not allowed from an
    /// extension. Starting protection from an extension is allowed (it can
    /// only ever make output safer); stopping is allowed too.
    pub const fn allowed_for(&self, caller: Caller) -> bool {
        match caller {
            Caller::DesktopUi => true,
            Caller::Extension => !matches!(self, Command::SelectInputDevice(_)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    RequestTooLarge,
    MalformedRequest,
    UnsupportedProtocolVersion,
    UnknownCommand,
    InvalidArgument,
    NotPermitted,
    EngineNotReady,
    DeviceNotFound,
    PresetNotFound,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorBody {
    pub code: ErrorCode,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Response {
    pub protocol_version: u32,
    pub request_id: String,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorBody>,
}

impl Response {
    pub fn ok(request_id: impl Into<String>, payload: serde_json::Value) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            request_id: request_id.into(),
            ok: true,
            payload: Some(payload),
            error: None,
        }
    }

    pub fn err(request_id: impl Into<String>, code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            request_id: request_id.into(),
            ok: false,
            payload: None,
            error: Some(ErrorBody {
                code,
                message: message.into(),
            }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RejectedRequest {
    /// Echoed when it could be recovered; empty otherwise.
    pub request_id: String,
    pub code: ErrorCode,
    pub message: String,
}

impl RejectedRequest {
    fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            request_id: String::new(),
            code,
            message: message.into(),
        }
    }

    pub fn into_response(self) -> Response {
        Response::err(self.request_id, self.code, self.message)
    }
}

fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= MAX_ID_LEN
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | ':'))
        // No path traversal or separators, even though ids are never used
        // as paths: defence in depth (spec §10.1).
        && !s.contains("..")
}

/// Parse and validate a raw request from `caller`.
pub fn parse_request(raw: &[u8], caller: Caller) -> Result<Request, RejectedRequest> {
    if raw.len() > MAX_REQUEST_BYTES {
        return Err(RejectedRequest::new(
            ErrorCode::RequestTooLarge,
            "request exceeds size limit",
        ));
    }

    // Recover request_id for error replies where possible.
    let value: serde_json::Value = serde_json::from_slice(raw)
        .map_err(|_| RejectedRequest::new(ErrorCode::MalformedRequest, "invalid JSON"))?;
    let request_id = value
        .get("request_id")
        .and_then(|v| v.as_str())
        .filter(|s| valid_id(s))
        .unwrap_or_default()
        .to_owned();
    let reject = |code, msg: &str| RejectedRequest {
        request_id: request_id.clone(),
        code,
        message: msg.to_owned(),
    };

    match value.get("protocol_version").and_then(|v| v.as_u64()) {
        Some(v) if v == u64::from(PROTOCOL_VERSION) => {}
        Some(_) => {
            return Err(reject(
                ErrorCode::UnsupportedProtocolVersion,
                "unsupported protocol version",
            ))
        }
        None => {
            return Err(reject(
                ErrorCode::MalformedRequest,
                "missing protocol_version",
            ))
        }
    }

    let obj = value
        .as_object()
        .ok_or_else(|| reject(ErrorCode::MalformedRequest, "request must be an object"))?;
    if obj.keys().any(|k| !ENVELOPE_KEYS.contains(&k.as_str())) {
        return Err(reject(
            ErrorCode::MalformedRequest,
            "unknown envelope field",
        ));
    }
    let cmd_name = obj
        .get("command")
        .and_then(|v| v.as_str())
        .ok_or_else(|| reject(ErrorCode::MalformedRequest, "missing command"))?;
    if !KNOWN_COMMANDS.contains(&cmd_name) {
        return Err(reject(ErrorCode::UnknownCommand, "unknown command"));
    }
    let payload = obj
        .get("payload")
        .cloned()
        .unwrap_or_else(|| serde_json::Value::Object(Default::default()));
    let command = Command::from_parts(cmd_name, payload)
        .map_err(|_| reject(ErrorCode::MalformedRequest, "payload does not match schema"))?;
    let req = Request {
        protocol_version: PROTOCOL_VERSION,
        request_id: request_id.clone(),
        command,
    };

    if !valid_id(&req.request_id) {
        return Err(reject(ErrorCode::InvalidArgument, "invalid request_id"));
    }

    match &req.command {
        Command::SelectInputDevice(p) if !valid_id(&p.device_id) => {
            return Err(reject(ErrorCode::InvalidArgument, "invalid device_id"))
        }
        Command::SelectVoicePreset(p) if !valid_id(&p.preset_id) => {
            return Err(reject(ErrorCode::InvalidArgument, "invalid preset_id"))
        }
        _ => {}
    }

    if !req.command.allowed_for(caller) {
        return Err(reject(
            ErrorCode::NotPermitted,
            "command not permitted for caller",
        ));
    }

    Ok(req)
}

pub const KNOWN_COMMANDS: [&str; 9] = [
    "get_status",
    "list_input_devices",
    "select_input_device",
    "list_voice_presets",
    "select_voice_preset",
    "start_protection",
    "stop_protection",
    "get_diagnostics",
    "open_settings",
];

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn req(cmd: &str, payload: &str) -> Vec<u8> {
        format!(
            r#"{{"protocol_version":1,"request_id":"3f2b-11","command":"{cmd}","payload":{payload}}}"#
        )
        .into_bytes()
    }

    #[test]
    fn parses_every_known_command() {
        for cmd in KNOWN_COMMANDS {
            let payload = match cmd {
                "select_input_device" => r#"{"device_id":"BuiltInMic"}"#,
                "select_voice_preset" => r#"{"preset_id":"neutral-low"}"#,
                _ => "{}",
            };
            let r = parse_request(&req(cmd, payload), Caller::DesktopUi).unwrap();
            assert_eq!(r.command.name(), cmd);
        }
    }

    #[test]
    fn rejects_unknown_command() {
        let e = parse_request(&req("record_audio", "{}"), Caller::DesktopUi).unwrap_err();
        assert_eq!(e.code, ErrorCode::UnknownCommand);
        assert_eq!(e.request_id, "3f2b-11");
    }

    #[test]
    fn rejects_wrong_version() {
        let raw = br#"{"protocol_version":2,"request_id":"a","command":"get_status","payload":{}}"#;
        let e = parse_request(raw, Caller::DesktopUi).unwrap_err();
        assert_eq!(e.code, ErrorCode::UnsupportedProtocolVersion);
    }

    #[test]
    fn rejects_oversized() {
        let big = vec![b' '; MAX_REQUEST_BYTES + 1];
        let e = parse_request(&big, Caller::DesktopUi).unwrap_err();
        assert_eq!(e.code, ErrorCode::RequestTooLarge);
    }

    #[test]
    fn rejects_extra_payload_fields() {
        // e.g. an attempt to smuggle a model path.
        let e = parse_request(
            &req(
                "select_voice_preset",
                r#"{"preset_id":"x","model_path":"/tmp/evil.onnx"}"#,
            ),
            Caller::DesktopUi,
        )
        .unwrap_err();
        assert_eq!(e.code, ErrorCode::MalformedRequest);
    }

    #[test]
    fn rejects_payload_on_empty_commands() {
        let e = parse_request(
            &req("get_status", r#"{"audio":[0.1,0.2]}"#),
            Caller::Extension,
        )
        .unwrap_err();
        assert_eq!(e.code, ErrorCode::MalformedRequest);
    }

    #[test]
    fn rejects_path_like_ids() {
        let e = parse_request(
            &req("select_voice_preset", r#"{"preset_id":"../../etc/passwd"}"#),
            Caller::DesktopUi,
        )
        .unwrap_err();
        assert_eq!(e.code, ErrorCode::InvalidArgument);
    }

    #[test]
    fn extension_cannot_select_physical_mic() {
        let e = parse_request(
            &req("select_input_device", r#"{"device_id":"BuiltInMic"}"#),
            Caller::Extension,
        )
        .unwrap_err();
        assert_eq!(e.code, ErrorCode::NotPermitted);
    }

    #[test]
    fn extension_can_get_status() {
        assert!(parse_request(&req("get_status", "{}"), Caller::Extension).is_ok());
    }

    #[test]
    fn rejects_garbage() {
        let e = parse_request(b"not json", Caller::Extension).unwrap_err();
        assert_eq!(e.code, ErrorCode::MalformedRequest);
    }

    #[test]
    fn response_envelope_shape() {
        let r = Response::err(
            "id1",
            ErrorCode::EngineNotReady,
            "The anonymization engine is not ready.",
        );
        let v = serde_json::to_value(&r).unwrap();
        assert_eq!(v["ok"], false);
        assert_eq!(v["error"]["code"], "ENGINE_NOT_READY");
        assert!(v.get("payload").is_none());
    }

    #[test]
    fn status_serializes_with_snake_case_states() {
        let s = EngineStatus::stopped();
        let v = serde_json::to_value(&s).unwrap();
        assert_eq!(v["state"], "stopped");
        assert_eq!(v["destination_verification"], "not_protected");
    }
}
