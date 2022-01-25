//! Machine-checkable acceptance gate definitions (`G01` through `G06`),
//! provenance enforcement invariants, and deployment readiness policy contracts.

use serde::{Deserialize, Serialize};

use crate::telemetry::GateStatus;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateRequirementSpec {
    pub gate_id: String,
    pub title: String,
    pub blocking: bool,
    pub min_threshold: f64,
    pub metric_unit: String,
    pub rationale: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateAuditOutcome {
    pub gate_id: String,
    pub observed_value: f64,
    pub threshold: f64,
    pub status: GateStatus,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcceptancePolicySuite {
    pub schema_version: String,
    pub require_all_blocking_gates: bool,
    pub require_zero_leakage: bool,
    pub require_offline_weights: bool,
    pub max_ece_threshold: f64,
    pub min_numeric_preservation: f64,
    pub max_unseen_confidence: f32,
    pub min_negative_controls_rejected: usize,
    pub gates: Vec<GateRequirementSpec>,
}

impl Default for AcceptancePolicySuite {
    fn default() -> Self {
        Self {
            schema_version: "manytongues.audit_policy.v1".to_string(),
            require_all_blocking_gates: true,
            require_zero_leakage: true,
            require_offline_weights: true,
            max_ece_threshold: 0.12,
            min_numeric_preservation: 0.90,
            max_unseen_confidence: 0.45,
            min_negative_controls_rejected: 5,
            gates: vec![
                GateRequirementSpec {
                    gate_id: "G01".to_string(),
                    title: "Corpus Cleanliness, License Clearance & Split Isolation".to_string(),
                    blocking: true,
                    min_threshold: 1.0,
                    metric_unit: "boolean".to_string(),
                    rationale: "No train/dev/test/unseen hash overlap and 100% allowlisted licenses.".to_string(),
                },
                GateRequirementSpec {
                    gate_id: "G02".to_string(),
                    title: "Independent Subword Vocabulary & Cross-Script Parity".to_string(),
                    blocking: true,
                    min_threshold: 0.95,
                    metric_unit: "roundtrip_rate".to_string(),
                    rationale: "Unigram/BPE lossless byte-fallback round-trip parity across all 5 scripts.".to_string(),
                },
                GateRequirementSpec {
                    gate_id: "G03".to_string(),
                    title: "From-Scratch 3-Seed Multilingual Convergence & Baseline Comparison".to_string(),
                    blocking: true,
                    min_threshold: 3.0,
                    metric_unit: "seed_count".to_string(),
                    rationale: "Three independent random seeds plus bilingual and retrieval baselines.".to_string(),
                },
                GateRequirementSpec {
                    gate_id: "G04".to_string(),
                    title: "Verification, Confidence Ceilings & 5 Semantic Negative Controls".to_string(),
                    blocking: true,
                    min_threshold: 5.0,
                    metric_unit: "rejected_controls".to_string(),
                    rationale: "Rust verifier must reject all 5 semantic tamper controls and enforce ceilings.".to_string(),
                },
                GateRequirementSpec {
                    gate_id: "G05".to_string(),
                    title: "Reversible Placeholders, Code-Switching & Constrained Glossary Integrity".to_string(),
                    blocking: true,
                    min_threshold: 0.90,
                    metric_unit: "preservation_rate".to_string(),
                    rationale: "Numbers, emails, URLs, brands, and glossary slots survive translation.".to_string(),
                },
                GateRequirementSpec {
                    gate_id: "G06".to_string(),
                    title: "Live Axum Server, SQLite Revisions, Exports & Web UI Exercise".to_string(),
                    blocking: true,
                    min_threshold: 1.0,
                    metric_unit: "boolean".to_string(),
                    rationale: "End-to-end API, revision provenance, multi-format export, and Web UI verification.".to_string(),
                },
            ],
        }
    }
}

impl AcceptancePolicySuite {
    /// Evaluates observed metrics against `GateRequirementSpec` thresholds.
    pub fn check_numeric_invariant(
        &self,
        observed_num_rate: f64,
        observed_ece: f64,
        rejected_controls: usize,
        leakage_clean: bool,
    ) -> Vec<GateAuditOutcome> {
        vec![
            GateAuditOutcome {
                gate_id: "G01".to_string(),
                observed_value: if leakage_clean { 1.0 } else { 0.0 },
                threshold: 1.0,
                status: if leakage_clean {
                    GateStatus::Passed
                } else {
                    GateStatus::Failed
                },
                detail: format!("leakage_clean={leakage_clean}"),
            },
            GateAuditOutcome {
                gate_id: "G04".to_string(),
                observed_value: rejected_controls as f64,
                threshold: self.min_negative_controls_rejected as f64,
                status: if rejected_controls >= self.min_negative_controls_rejected
                    && observed_ece <= self.max_ece_threshold
                {
                    GateStatus::Passed
                } else {
                    GateStatus::Failed
                },
                detail: format!(
                    "rejected={rejected_controls}/{}, ece={observed_ece:.4} <= {:.4}",
                    self.min_negative_controls_rejected, self.max_ece_threshold
                ),
            },
            GateAuditOutcome {
                gate_id: "G05".to_string(),
                observed_value: observed_num_rate,
                threshold: self.min_numeric_preservation,
                status: if observed_num_rate >= self.min_numeric_preservation {
                    GateStatus::Passed
                } else {
                    GateStatus::Failed
                },
                detail: format!(
                    "numeric_preservation={observed_num_rate:.4} >= {:.4}",
                    self.min_numeric_preservation
                ),
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy_covers_all_six_gates_and_checks_thresholds() {
        let suite = AcceptancePolicySuite::default();
        assert_eq!(suite.gates.len(), 6);
        let pass = suite.check_numeric_invariant(0.95, 0.08, 5, true);
        assert!(pass.iter().all(|g| g.status == GateStatus::Passed));

        let fail = suite.check_numeric_invariant(0.50, 0.25, 3, false);
        assert!(fail.iter().all(|g| g.status == GateStatus::Failed));
    }
}
