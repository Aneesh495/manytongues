//! Canonical EvidenceBundle SHA-256 sealing helper for verification pipelines.

use std::fs;
use std::path::PathBuf;

use manytongues_eval::EvidenceBundle;
use manytongues_spec::{ErrorCode, ManyTonguesError, Result};

/// Reads an `EvidenceBundle` JSON file, seals its canonical SHA-256 using
/// `EvidenceBundle::seal()`, and writes the sealed JSON back in-place (or to `--out`).
pub fn run_seal_evidence_command(bundle_path: PathBuf, out: Option<PathBuf>) -> Result<()> {
    let raw = fs::read_to_string(&bundle_path).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Read evidence bundle {}: {e}", bundle_path.display()),
        )
    })?;
    let mut bundle: EvidenceBundle = serde_json::from_str(&raw).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Parse evidence bundle: {e}"),
        )
    })?;
    bundle.seal();
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Serialize sealed bundle: {e}"),
        )
    })?;
    let target = out.unwrap_or(bundle_path);
    fs::write(&target, json).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Write sealed bundle {}: {e}", target.display()),
        )
    })?;
    println!(
        "Sealed evidence bundle {} -> sha256 {}",
        target.display(),
        bundle.bundle_sha256
    );
    Ok(())
}
