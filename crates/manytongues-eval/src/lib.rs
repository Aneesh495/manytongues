//! Evaluation metrics (BLEU-4, chrF++, TER, numeric preservation), calibrated quality
//! estimation (Platt scaling, ECE, Brier), bilingual error taxonomy, and independent
//! verification with semantic negative controls.

pub mod bootstrap;
pub mod breakdown;
pub mod metrics;
pub mod qe;
pub mod taxonomy;
pub mod verifier;

pub use bootstrap::{paired_bootstrap_chrf, BootstrapComparison};
pub use breakdown::{compute_granular_breakdown, BucketMetrics, GranularBreakdownReport};
pub use metrics::{
    compute_chrf_pp, compute_corpus_bleu, compute_numeric_preservation, compute_sentence_bleu,
    compute_ter, CorpusScoreSummary,
};
pub use qe::{calibrate_confidence, evaluate_qe_calibration, PlattCalibrator, QeCalibrationReport};
pub use taxonomy::{classify_error_modes, ErrorAuditRecord, ErrorMode};
pub use verifier::{
    run_negative_controls, verify_evidence_bundle, EvidenceBundle, EvaluatedExample,
    NegativeControlOutcome, VerificationReport,
};
