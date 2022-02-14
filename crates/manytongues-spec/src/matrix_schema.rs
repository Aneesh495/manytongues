//! Query, filter, trajectory coverage summary, and release-to-release diff helpers
//! over `CapabilityMatrix` artifacts.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::contracts::{CapabilityCell, CapabilityMatrix, RouteStatus};
use crate::registry::{LanguageId, ScriptCode};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrajectoryCoverageSummary {
    pub script_pair: String,
    pub total_cells: usize,
    pub validated_direct: usize,
    pub validated_pivot: usize,
    pub unvalidated_preview: usize,
    pub unsupported: usize,
    pub mean_chrf: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixCellDelta {
    pub pair: String,
    pub baseline_status: RouteStatus,
    pub candidate_status: RouteStatus,
    pub chrf_delta: Option<f32>,
    pub regression: bool,
}

/// Filters `CapabilityMatrix` cells matching optional source script, target script, or minimum status.
pub fn filter_matrix_cells<'a>(
    matrix: &'a CapabilityMatrix,
    src_script: Option<ScriptCode>,
    tgt_script: Option<ScriptCode>,
    validated_only: bool,
) -> Vec<&'a CapabilityCell> {
    matrix
        .cells
        .iter()
        .filter(|c| {
            let s_ok = src_script
                .map(|s| c.source.script() == s)
                .unwrap_or(true);
            let t_ok = tgt_script
                .map(|t| c.target.script() == t)
                .unwrap_or(true);
            let v_ok = !validated_only || c.status.is_validated();
            s_ok && t_ok && v_ok
        })
        .collect()
}

/// Aggregates matrix status counts and mean chrF++ per `(SourceScript->TargetScript)`.
pub fn summarize_script_matrix_coverage(matrix: &CapabilityMatrix) -> Vec<TrajectoryCoverageSummary> {
    let mut grouped: BTreeMap<String, Vec<&CapabilityCell>> = BTreeMap::new();
    for cell in &matrix.cells {
        let key = format!("{:?}->{:?}", cell.source.script(), cell.target.script());
        grouped.entry(key).or_default().push(cell);
    }

    grouped
        .into_iter()
        .map(|(script_pair, cells)| {
            let mut validated_direct = 0usize;
            let mut validated_pivot = 0usize;
            let mut unvalidated_preview = 0usize;
            let mut unsupported = 0usize;
            let mut chrf_sum = 0.0_f32;
            let mut chrf_n = 0usize;

            for c in &cells {
                match c.status {
                    RouteStatus::ValidatedDirect => validated_direct += 1,
                    RouteStatus::ValidatedPivot => validated_pivot += 1,
                    RouteStatus::UnvalidatedPreview => unvalidated_preview += 1,
                    RouteStatus::Unsupported | RouteStatus::AbstainedLowConfidence => {
                        unsupported += 1
                    }
                    RouteStatus::PivotDegraded => validated_pivot += 1,
                }
                if let Some(chrf) = c.chrf {
                    chrf_sum += chrf;
                    chrf_n += 1;
                }
            }
            TrajectoryCoverageSummary {
                script_pair,
                total_cells: cells.len(),
                validated_direct,
                validated_pivot,
                unvalidated_preview,
                unsupported,
                mean_chrf: if chrf_n > 0 {
                    Some(chrf_sum / chrf_n as f32)
                } else {
                    None
                },
            }
        })
        .collect()
}

/// Diffs two `CapabilityMatrix` snapshots pair-by-pair, flagging cells whose chrF drops > 2.0
/// or whose route status regresses from validated to unvalidated/unsupported.
pub fn diff_capability_matrices(
    baseline: &CapabilityMatrix,
    candidate: &CapabilityMatrix,
) -> Vec<MatrixCellDelta> {
    let mut base_map: BTreeMap<(&LanguageId, &LanguageId), &CapabilityCell> = BTreeMap::new();
    for c in &baseline.cells {
        base_map.insert((&c.source, &c.target), c);
    }

    let mut deltas = Vec::new();
    for cand in &candidate.cells {
        if let Some(base) = base_map.get(&(&cand.source, &cand.target)) {
            let chrf_delta = match (base.chrf, cand.chrf) {
                (Some(b), Some(c)) => Some(c - b),
                _ => None,
            };
            let status_regressed = base.status.is_validated() && !cand.status.is_validated();
            let chrf_regressed = chrf_delta.map(|d| d < -2.0).unwrap_or(false);
            if status_regressed || chrf_delta.map(|d| d.abs() > 0.01).unwrap_or(false) || base.status != cand.status {
                deltas.push(MatrixCellDelta {
                    pair: format!("{}->{}", cand.source, cand.target),
                    baseline_status: base.status,
                    candidate_status: cand.status,
                    chrf_delta,
                    regression: status_regressed || chrf_regressed,
                });
            }
        }
    }
    deltas
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn summarizes_and_diffs_capability_matrices() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let ru = LanguageId::parse("rus_Cyrl").unwrap();

        let make_cell = |s: &LanguageId, t: &LanguageId, st: RouteStatus, chrf: f32| CapabilityCell {
            source: s.clone(),
            target: t.clone(),
            status: st,
            hops: vec![s.clone(), t.clone()],
            train_pairs: 1000,
            eval_sentences: 100,
            bleu: Some(chrf * 0.4),
            chrf: Some(chrf),
            qe_ece: Some(0.08),
            numeric_preservation: Some(0.95),
            notes: "test".to_string(),
        };

        let m1 = CapabilityMatrix {
            schema_version: "1".to_string(),
            generated_at: Utc::now(),
            model_id: "seed17".to_string(),
            languages: vec![en.clone(), fr.clone(), ru.clone()],
            scripts: vec![ScriptCode::Latn, ScriptCode::Cyrl],
            summary: BTreeMap::new(),
            cells: vec![
                make_cell(&en, &fr, RouteStatus::ValidatedDirect, 50.0),
                make_cell(&en, &ru, RouteStatus::ValidatedDirect, 45.0),
            ],
        };
        let m2 = CapabilityMatrix {
            schema_version: "1".to_string(),
            generated_at: Utc::now(),
            model_id: "seed17".to_string(),
            languages: vec![en.clone(), fr.clone(), ru.clone()],
            scripts: vec![ScriptCode::Latn, ScriptCode::Cyrl],
            summary: BTreeMap::new(),
            cells: vec![
                make_cell(&en, &fr, RouteStatus::ValidatedDirect, 52.0),
                make_cell(&en, &ru, RouteStatus::ValidatedDirect, 41.0),
            ],
        };

        let cov = summarize_script_matrix_coverage(&m1);
        assert_eq!(cov.len(), 2);
        let deltas = diff_capability_matrices(&m1, &m2);
        assert_eq!(deltas.len(), 2);
        assert!(!deltas[0].regression);
        assert!(deltas[1].regression);
    }
}
