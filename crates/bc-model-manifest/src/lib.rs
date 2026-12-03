//! Model manifest (spec §5.4).
//!
//! A model may only be loaded after:
//! 1. the manifest's signature is verified (see [`SignatureVerifier`]);
//! 2. the artifact's SHA-256 matches the manifest;
//! 3. the manifest declares a licence that has been approved for
//!    distribution (`license.commercial_use_approved`).
//!
//! Signature scheme is not chosen yet (ADR-0004 covers packaging and
//! signing). Until then, the only verifier provided is one that rejects
//! everything, so nothing can be loaded by accident.

use bc_anonymizer::VerifiedModel;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const MANIFEST_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LicenseInfo {
    /// SPDX identifier(s) for the inference code shipped with the model.
    pub code_spdx: String,
    /// Licence for the weights. Often differs from the code licence.
    pub weights_license: String,
    /// Set only after legal review (spec §16.3).
    pub commercial_use_approved: bool,
    /// Datasets the weights were trained on, for provenance.
    pub training_data: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TensorSpec {
    pub name: String,
    /// -1 means dynamic.
    pub shape: Vec<i64>,
    pub dtype: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelManifest {
    pub schema_version: u32,
    pub model_id: String,
    pub version: String,
    /// File name relative to the manifest's directory. No separators.
    pub artifact: String,
    /// Lower-case hex SHA-256 of the artifact.
    pub sha256: String,
    pub sample_rate: u32,
    pub frame_size: usize,
    pub lookahead: usize,
    pub runtime: String,
    pub inputs: Vec<TensorSpec>,
    pub outputs: Vec<TensorSpec>,
    pub license: LicenseInfo,
    /// Preset ids this model supports.
    pub presets: Vec<String>,
}

#[derive(Debug)]
pub enum ManifestError {
    Parse(String),
    UnsupportedSchema(u32),
    BadSignature,
    InvalidArtifactName,
    Io(std::io::Error),
    ChecksumMismatch { expected: String, actual: String },
    LicenseNotApproved,
    InvalidField(&'static str),
}

impl fmt::Display for ManifestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(e) => write!(f, "manifest parse error: {e}"),
            Self::UnsupportedSchema(v) => write!(f, "unsupported manifest schema {v}"),
            Self::BadSignature => write!(f, "manifest signature invalid"),
            Self::InvalidArtifactName => write!(f, "artifact name must be a plain file name"),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::ChecksumMismatch { expected, actual } => {
                write!(f, "checksum mismatch: expected {expected}, got {actual}")
            }
            Self::LicenseNotApproved => write!(f, "model licence not approved for distribution"),
            Self::InvalidField(n) => write!(f, "invalid field: {n}"),
        }
    }
}

impl std::error::Error for ManifestError {}

/// Verifies the detached signature over the raw manifest bytes.
pub trait SignatureVerifier {
    fn verify(&self, manifest_bytes: &[u8], signature: &[u8]) -> bool;
}

/// Default verifier until the signing scheme lands: rejects everything.
#[derive(Debug, Default, Clone, Copy)]
pub struct RejectAll;

impl SignatureVerifier for RejectAll {
    fn verify(&self, _: &[u8], _: &[u8]) -> bool {
        false
    }
}

/// Options for development builds only.
#[derive(Debug, Clone, Copy, Default)]
pub struct VerifyOptions {
    /// Allow models whose licence is not yet approved (model-lab /
    /// developer builds). Release builds must keep this `false`.
    pub allow_unapproved_license: bool,
}

pub fn parse(manifest_bytes: &[u8]) -> Result<ModelManifest, ManifestError> {
    let m: ModelManifest =
        serde_json::from_slice(manifest_bytes).map_err(|e| ManifestError::Parse(e.to_string()))?;
    if m.schema_version != MANIFEST_SCHEMA_VERSION {
        return Err(ManifestError::UnsupportedSchema(m.schema_version));
    }
    if m.sample_rate == 0 {
        return Err(ManifestError::InvalidField("sample_rate"));
    }
    if m.frame_size == 0 {
        return Err(ManifestError::InvalidField("frame_size"));
    }
    if m.sha256.len() != 64 || !m.sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(ManifestError::InvalidField("sha256"));
    }
    if m.artifact.is_empty()
        || m.artifact.contains('/')
        || m.artifact.contains('\\')
        || m.artifact.starts_with('.')
    {
        return Err(ManifestError::InvalidArtifactName);
    }
    Ok(m)
}

pub fn sha256_file(path: &Path) -> Result<String, ManifestError> {
    let mut f = std::fs::File::open(path).map_err(ManifestError::Io)?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf).map_err(ManifestError::Io)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Full verification: signature → schema → checksum → licence.
pub fn verify(
    manifest_bytes: &[u8],
    signature: &[u8],
    model_dir: &Path,
    verifier: &dyn SignatureVerifier,
    opts: VerifyOptions,
) -> Result<VerifiedModel, ManifestError> {
    if !verifier.verify(manifest_bytes, signature) {
        return Err(ManifestError::BadSignature);
    }
    let m = parse(manifest_bytes)?;
    let artifact_path: PathBuf = model_dir.join(&m.artifact);
    let actual = sha256_file(&artifact_path)?;
    if !actual.eq_ignore_ascii_case(&m.sha256) {
        return Err(ManifestError::ChecksumMismatch {
            expected: m.sha256,
            actual,
        });
    }
    if !m.license.commercial_use_approved && !opts.allow_unapproved_license {
        return Err(ManifestError::LicenseNotApproved);
    }
    Ok(VerifiedModel {
        model_id: m.model_id,
        version: m.version,
        sample_rate: m.sample_rate,
        frame_size: m.frame_size,
        lookahead: m.lookahead,
        artifact_path,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    struct AcceptAll;
    impl SignatureVerifier for AcceptAll {
        fn verify(&self, _: &[u8], _: &[u8]) -> bool {
            true
        }
    }

    const ARTIFACT: &[u8] = b"fake model bytes";

    fn manifest(sha: &str, approved: bool, artifact: &str) -> Vec<u8> {
        format!(
            r#"{{
              "schema_version": 1,
              "model_id": "test-model",
              "version": "0.1.0",
              "artifact": "{artifact}",
              "sha256": "{sha}",
              "sample_rate": 16000,
              "frame_size": 1600,
              "lookahead": 320,
              "runtime": "onnxruntime",
              "inputs": [{{"name":"audio","shape":[1,-1],"dtype":"float32"}}],
              "outputs": [{{"name":"audio","shape":[1,-1],"dtype":"float32"}}],
              "license": {{
                "code_spdx": "MIT",
                "weights_license": "MIT",
                "commercial_use_approved": {approved},
                "training_data": ["test"]
              }},
              "presets": ["neutral-low"]
            }}"#
        )
        .into_bytes()
    }

    fn setup() -> (PathBuf, String) {
        let dir = std::env::temp_dir().join(format!("bc-manifest-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("model.onnx"), ARTIFACT).unwrap();
        let sha = hex::encode(Sha256::digest(ARTIFACT));
        (dir, sha)
    }

    #[test]
    fn default_verifier_rejects_everything() {
        let (dir, sha) = setup();
        let err = verify(
            &manifest(&sha, true, "model.onnx"),
            b"sig",
            &dir,
            &RejectAll,
            VerifyOptions::default(),
        )
        .unwrap_err();
        assert!(matches!(err, ManifestError::BadSignature));
    }

    #[test]
    fn verifies_good_model() {
        let (dir, sha) = setup();
        let m = verify(
            &manifest(&sha, true, "model.onnx"),
            b"sig",
            &dir,
            &AcceptAll,
            VerifyOptions::default(),
        )
        .unwrap();
        assert_eq!(m.sample_rate, 16000);
    }

    #[test]
    fn detects_tampering() {
        let (dir, _) = setup();
        let wrong = "0".repeat(64);
        let err = verify(
            &manifest(&wrong, true, "model.onnx"),
            b"sig",
            &dir,
            &AcceptAll,
            VerifyOptions::default(),
        )
        .unwrap_err();
        assert!(matches!(err, ManifestError::ChecksumMismatch { .. }));
    }

    #[test]
    fn unapproved_license_blocked_by_default() {
        let (dir, sha) = setup();
        let err = verify(
            &manifest(&sha, false, "model.onnx"),
            b"sig",
            &dir,
            &AcceptAll,
            VerifyOptions::default(),
        )
        .unwrap_err();
        assert!(matches!(err, ManifestError::LicenseNotApproved));
        assert!(verify(
            &manifest(&sha, false, "model.onnx"),
            b"sig",
            &dir,
            &AcceptAll,
            VerifyOptions {
                allow_unapproved_license: true
            },
        )
        .is_ok());
    }

    #[test]
    fn rejects_path_traversal_artifact() {
        let (_, sha) = setup();
        for bad in ["../model.onnx", "sub/model.onnx", ".hidden"] {
            assert!(matches!(
                parse(&manifest(&sha, true, bad)),
                Err(ManifestError::InvalidArtifactName)
            ));
        }
    }

    #[test]
    fn rejects_unknown_fields() {
        let (_, sha) = setup();
        let mut s = String::from_utf8(manifest(&sha, true, "model.onnx")).unwrap();
        s = s.replacen(
            "\"schema_version\"",
            "\"remote_url\": \"https://x\", \"schema_version\"",
            1,
        );
        assert!(matches!(parse(s.as_bytes()), Err(ManifestError::Parse(_))));
    }
}
