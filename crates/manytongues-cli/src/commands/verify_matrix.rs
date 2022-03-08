//! CLI matrix validator ensuring published `capability_matrix.json` obeys all route status
//! confidence ceilings and zero unvalidated/unsupported score leakage.

use std::fs;
use std::path::PathBuf;

use manytongues_spec::{
    summarize_script_matrix_coverage, CapabilityMatrix, ErrorCode, ManyTonguesError, Result,
    RouteStatus,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct VerifyMatrixReport {
    pub valid: bool,
    pub total_cells: usize,
    pub script_pairs: usize,
    pub violations: Vec<String>,
}

/// Validates a serialized `CapabilityMatrix` JSON against confidence ceiling and evaluation contracts.
pub fn run_verify_matrix_command(matrix_path: PathBuf) -> Result<()> {
    let raw = fs::read_to_string(&matrix_path).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Read capability matrix {}: {e}", matrix_path.display()),
        )
    })?;
    let matrix: CapabilityMatrix = serde_json::from_str(&raw).map_err(|e| {
        ManyTonguesError::new(ErrorCode::InvalidConfig, format!("Parse matrix JSON: {e}"))
    })?;

    let mut violations = Vec::new();
    for cell in &matrix.cells {
        if cell.status == RouteStatus::Unsupported
            && (cell.bleu.unwrap_or(0.0) > 0.0 || cell.chrf.unwrap_or(0.0) > 0.0)
        {
            violations.push(format!(
                "Unsupported cell {}->{} reports non-zero BLEU/chrF",
                cell.source, cell.target
            ));
        }
        if !cell.status.is_validated() && cell.status.confidence_ceiling() > 0.72 {
            violations.push(format!(
                "Cell {}->{} ceiling {:?} exceeds 0.72",
                cell.source,
                cell.target,
                cell.status.confidence_ceiling()
            ));
        }
    }

    let script_cov = summarize_script_matrix_coverage(&matrix);
    let rep = VerifyMatrixReport {
        valid: violations.is_empty() && !matrix.cells.is_empty(),
        total_cells: matrix.cells.len(),
        script_pairs: script_cov.len(),
        violations: violations.clone(),
    };
    println!("{}", serde_json::to_string_pretty(&rep).unwrap());

    if !rep.valid {
        return Err(ManyTonguesError::new(
            ErrorCode::NegativeControlFailure,
            format!("Capability matrix failed verification: {:?}", violations),
        ));
    }
    Ok(())
}
