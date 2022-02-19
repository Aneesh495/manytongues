//! CLI regression comparison command diffing two `EvidenceBundle` artifacts
//! or exporting a `CapabilityMatrix` CSV summary.

use std::fs;
use std::path::PathBuf;

use manytongues_eval::{compare_evidence_bundles, EvidenceBundle};
use manytongues_spec::{ErrorCode, ManyTonguesError, Result};

/// Runs release-over-release comparison between `baseline` and `candidate` EvidenceBundles.
pub fn run_compare_runs_command(
    baseline: PathBuf,
    candidate: PathBuf,
    out: Option<PathBuf>,
) -> Result<()> {
    let raw_b = fs::read_to_string(&baseline).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Read baseline bundle {}: {e}", baseline.display()),
        )
    })?;
    let raw_c = fs::read_to_string(&candidate).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Read candidate bundle {}: {e}", candidate.display()),
        )
    })?;
    let b_bundle: EvidenceBundle = serde_json::from_str(&raw_b).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Parse baseline bundle: {e}"))
    })?;
    let c_bundle: EvidenceBundle = serde_json::from_str(&raw_c).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Parse candidate bundle: {e}"))
    })?;

    let report = compare_evidence_bundles(&b_bundle, &c_bundle);
    let json = serde_json::to_string_pretty(&report).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Serialize compare report: {e}"))
    })?;

    if let Some(p) = out {
        fs::write(&p, &json).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Write compare report: {e}"))
        })?;
    } else {
        println!("{json}");
    }

    if !report.passes_non_regression_gate {
        return Err(ManyTonguesError::new(
            ErrorCode::NegativeControlFailure,
            format!("Regression gate failed: {:?}", report.warnings),
        ));
    }
    Ok(())
}
