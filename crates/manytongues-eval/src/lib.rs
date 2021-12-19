//! Evaluation metrics (BLEU-4, chrF++, TER, numeric preservation), calibrated quality
//! estimation (Platt scaling, ECE, Brier), bilingual error taxonomy, and independent
//! verification with semantic negative controls.

pub mod bootstrap;
pub mod breakdown;
pub mod comet_proxy;
pub mod drift_report;
pub mod gate_runner;
pub mod human_eval;
pub mod latency_bench;
pub mod metrics;
pub mod qe;
pub mod qe_features;
pub mod regression_suite;
pub mod script_audit;
pub mod taxonomy;
pub mod verifier;

pub use bootstrap::{paired_bootstrap_chrf, BootstrapComparison};
pub use breakdown::{compute_granular_breakdown, BucketMetrics, GranularBreakdownReport};
pub use comet_proxy::{compute_composite_mt_score, CompositeScoreBreakdown};
pub use drift_report::{compute_seed_drift, SeedDriftSummary};
pub use gate_runner::evaluate_acceptance_gates;
pub use human_eval::{cohens_kappa, generate_review_worksheet, FluencyRating, ReviewWorksheetItem};
pub use latency_bench::{summarize_latency, LatencySummary};
pub use metrics::{
    compute_chrf_pp, compute_corpus_bleu, compute_numeric_preservation, compute_sentence_bleu,
    compute_ter, CorpusScoreSummary,
};
pub use qe::{calibrate_confidence, evaluate_qe_calibration, PlattCalibrator, QeCalibrationReport};
pub use qe_features::{extract_qe_features, score_qe_features, QeFeatureVector, QeFeatureWeights};
pub use regression_suite::{run_deterministic_invariants, InvariantCheckItem};
pub use script_audit::{audit_target_orthography, OrthographyAudit};
pub use taxonomy::{classify_error_modes, ErrorAuditRecord, ErrorMode};
pub use verifier::{
    run_negative_controls, verify_evidence_bundle, EvidenceBundle, EvaluatedExample,
    NegativeControlOutcome, VerificationReport,
};
