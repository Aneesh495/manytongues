//! Evaluation metrics (BLEU-4, chrF++, TER, numeric preservation), calibrated quality
//! estimation (Platt scaling, ECE, Brier), bilingual error taxonomy, and independent
//! verification with semantic negative controls.

pub mod bootstrap;
pub mod breakdown;
pub mod calibration_plot;
pub mod comet_proxy;
pub mod confidence_histogram;
pub mod domain_eval;
pub mod drift_report;
pub mod error_taxonomy_rules;
pub mod fairness_audit;
pub mod gate_runner;
pub mod human_eval;
pub mod latency_bench;
pub mod latency_profiler;
pub mod metrics;
pub mod qe;
pub mod qe_features;
pub mod regression_diff;
pub mod regression_suite;
pub mod report_markdown;
pub mod script_audit;
pub mod statistical_sig;
pub mod taxonomy;
pub mod ter_alignment;
pub mod transcript_audit;
pub mod verifier;

pub use bootstrap::{paired_bootstrap_chrf, BootstrapComparison};
pub use breakdown::{compute_granular_breakdown, BucketMetrics, GranularBreakdownReport};
pub use calibration_plot::{render_comparison_svg, render_reliability_svg};
pub use comet_proxy::{compute_composite_mt_score, CompositeScoreBreakdown};
pub use confidence_histogram::{
    compute_risk_coverage_curve, ConfidenceHistogramBin, RiskCoveragePoint,
    SelectivePredictionSummary,
};
pub use domain_eval::{
    canonical_domain_label, compute_domain_and_script_eval, DomainBucketSummary, DomainEvalReport,
};
pub use drift_report::{compute_seed_drift, SeedDriftSummary};
pub use error_taxonomy_rules::{
    advice_for_error_mode, recommend_remediations, ErrorRemediationAdvice,
};
pub use fairness_audit::{audit_cross_script_fairness, CrossScriptFairnessReport, ScriptParitySummary};
pub use gate_runner::evaluate_acceptance_gates;
pub use human_eval::{cohens_kappa, generate_review_worksheet, FluencyRating, ReviewWorksheetItem};
pub use latency_bench::{summarize_latency, LatencySummary};
pub use latency_profiler::{profile_latency_distribution, LatencyProfileReport};
pub use metrics::{
    compute_chrf_pp, compute_corpus_bleu, compute_numeric_preservation, compute_sentence_bleu,
    compute_ter, CorpusScoreSummary,
};
pub use qe::{calibrate_confidence, evaluate_qe_calibration, PlattCalibrator, QeCalibrationReport};
pub use qe_features::{extract_qe_features, score_qe_features, QeFeatureVector, QeFeatureWeights};
pub use regression_diff::{compare_evidence_bundles, BundleComparisonReport};
pub use regression_suite::{run_deterministic_invariants, InvariantCheckItem};
pub use report_markdown::render_verification_markdown;
pub use script_audit::{audit_target_orthography, OrthographyAudit};
pub use statistical_sig::{approximate_randomization_chrf, ApproximateRandomizationReport};
pub use taxonomy::{classify_error_modes, ErrorAuditRecord, ErrorMode};
pub use ter_alignment::{compute_ter_operations, TerAlignmentSummary, TerEditKind, TerTokenOp};
pub use transcript_audit::{
    audit_translated_subtitles, parse_cue_duration_secs, SubtitleAuditFinding,
    TranscriptAuditReport,
};
pub use verifier::{
    run_negative_controls, verify_evidence_bundle, EvidenceBundle, EvaluatedExample,
    NegativeControlOutcome, VerificationReport,
};
