//! Release-over-release regression comparison suite auditing `EvidenceBundle` pairs
//! for quality drops, ECE drift, numeric fidelity degradation, or matrix cell regressions.

use manytongues_spec::{diff_capability_matrices, MatrixCellDelta};
use serde::{Deserialize, Serialize};

use crate::verifier::EvidenceBundle;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BundleComparisonReport {
    pub baseline_revision: String,
    pub candidate_revision: String,
    pub bleu4_delta: f64,
    pub chrf_delta: f64,
    pub numeric_delta: f64,
    pub regressed_matrix_cells: Vec<MatrixCellDelta>,
    pub improved_matrix_cells: usize,
    pub passes_non_regression_gate: bool,
    pub warnings: Vec<String>,
}

/// Compares a candidate `EvidenceBundle` against a baseline release `EvidenceBundle`,
/// enforcing non-regression bounds (`chrf_delta >= -1.5`, `numeric_delta >= -0.03`).
pub fn compare_evidence_bundles(
    baseline: &EvidenceBundle,
    candidate: &EvidenceBundle,
) -> BundleComparisonReport {
    let bleu4_delta = candidate.claimed_bleu4 - baseline.claimed_bleu4;
    let chrf_delta = candidate.claimed_chrf_pp - baseline.claimed_chrf_pp;
    let numeric_delta =
        candidate.claimed_numeric_preservation - baseline.claimed_numeric_preservation;

    let deltas = diff_capability_matrices(&baseline.matrix, &candidate.matrix);
    let regressed_matrix_cells: Vec<MatrixCellDelta> =
        deltas.iter().filter(|d| d.regression).cloned().collect();
    let improved_matrix_cells = deltas
        .iter()
        .filter(|d| !d.regression && d.chrf_delta.map(|v| v > 0.25).unwrap_or(false))
        .count();

    let mut warnings = Vec::new();
    if chrf_delta < -1.5 {
        warnings.push(format!("Overall chrF++ regressed by {chrf_delta:.2}"));
    }
    if numeric_delta < -0.03 {
        warnings.push(format!("Numeric preservation dropped by {numeric_delta:.3}"));
    }
    if !regressed_matrix_cells.is_empty() {
        warnings.push(format!(
            "{} capability matrix cell(s) regressed",
            regressed_matrix_cells.len()
        ));
    }

    let passes_non_regression_gate =
        chrf_delta >= -1.5 && numeric_delta >= -0.03 && candidate.leakage_checked;

    BundleComparisonReport {
        baseline_revision: baseline.source_revision.clone(),
        candidate_revision: candidate.source_revision.clone(),
        bleu4_delta,
        chrf_delta,
        numeric_delta,
        regressed_matrix_cells,
        improved_matrix_cells,
        passes_non_regression_gate,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use manytongues_spec::{CapabilityMatrix, ScriptCode};
    use std::collections::BTreeMap;

    #[test]
    fn compares_two_evidence_bundles_without_false_regression() {
        let matrix = CapabilityMatrix {
            schema_version: "1".to_string(),
            generated_at: Utc::now(),
            model_id: "seed17".to_string(),
            languages: vec![],
            scripts: vec![ScriptCode::Latn],
            cells: vec![],
            summary: BTreeMap::new(),
        };
        let b1 = EvidenceBundle {
            schema_version: "manytongues.evidence.v1".to_string(),
            created_at: Utc::now(),
            source_revision: "rev1".to_string(),
            vocab_sha256: "v".to_string(),
            model_sha256: "m".to_string(),
            split_manifest_sha256: "s".to_string(),
            leakage_checked: true,
            claimed_bleu4: 12.0,
            claimed_chrf_pp: 42.0,
            claimed_numeric_preservation: 0.94,
            claimed_sample_count: 0,
            examples: vec![],
            matrix: matrix.clone(),
            provenance_revisions: vec![],
            bundle_sha256: String::new(),
        };
        let mut b2 = b1.clone();
        b2.source_revision = "rev2".to_string();
        b2.claimed_chrf_pp = 45.2;
        b2.claimed_numeric_preservation = 0.96;

        let cmp = compare_evidence_bundles(&b1, &b2);
        assert!(cmp.passes_non_regression_gate);
        assert!((cmp.chrf_delta - 3.2).abs() < 1e-6);
    }
}
