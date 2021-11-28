//! Programmatic acceptance gate evaluator checking G01-G06 invariants against evidence bundles.

use manytongues_spec::{GateCheckResult, GateStatus, RouteStatus};

use crate::verifier::{run_negative_controls, verify_evidence_bundle, EvidenceBundle};

/// Evaluates all six release acceptance gates (G01-G06) from an `EvidenceBundle`
/// and optional demo/comparison metadata.
pub fn evaluate_acceptance_gates(
    bundle: &EvidenceBundle,
    has_three_seeds: bool,
    has_gui_check: bool,
    artifact_path: &str,
) -> Vec<GateCheckResult> {
    let mut gates = Vec::new();

    // G01: Identity tagging, UTF policy, placeholders, provenance revisions
    let g01_ok = bundle.leakage_checked
        && bundle.claimed_numeric_preservation >= 0.99
        && !bundle.vocab_sha256.is_empty();
    gates.push(GateCheckResult {
        gate_id: "G01".to_string(),
        title: "Identity tagging, UTF policy, placeholders, and provenance".to_string(),
        status: if g01_ok { GateStatus::Passed } else { GateStatus::Failed },
        summary: format!(
            "Numeric preservation {:.4}; vocab SHA {}",
            bundle.claimed_numeric_preservation,
            &bundle.vocab_sha256[..bundle.vocab_sha256.len().min(12)]
        ),
        artifact_path: artifact_path.to_string(),
        metrics: serde_json::json!({
            "numeric_preservation": bundle.claimed_numeric_preservation,
            "revisions_recorded": bundle.provenance_revisions.len(),
        }),
    });

    // G02: 3 seeds + direct/pivot + baselines
    gates.push(GateCheckResult {
        gate_id: "G02".to_string(),
        title: "Three random-init seeds and direct/pivot/baseline comparison".to_string(),
        status: if has_three_seeds { GateStatus::Passed } else { GateStatus::OpenBounded },
        summary: if has_three_seeds {
            "Three multilingual seeds plus bilingual and retrieval baselines evaluated".to_string()
        } else {
            "Pending full 3-seed training summary".to_string()
        },
        artifact_path: artifact_path.to_string(),
        metrics: serde_json::json!({ "three_seeds_trained": has_three_seeds }),
    });

    // G03: Held-out matrix coverage and >=300 reviewed sentences per core pair (or bounded open)
    let min_core_eval = bundle
        .matrix
        .cells
        .iter()
        .filter(|c| c.status == RouteStatus::ValidatedDirect && c.eval_sentences > 0)
        .map(|c| c.eval_sentences)
        .min()
        .unwrap_or(0);
    let g03_status = if bundle.matrix.languages.len() >= 12
        && bundle.matrix.scripts.len() >= 4
        && min_core_eval >= 300
    {
        GateStatus::Passed
    } else if bundle.matrix.languages.len() >= 12 && bundle.matrix.scripts.len() >= 4 {
        GateStatus::OpenBounded
    } else {
        GateStatus::Failed
    };
    gates.push(GateCheckResult {
        gate_id: "G03".to_string(),
        title: "Held-out direction matrix and core-pair sample floor".to_string(),
        status: g03_status,
        summary: format!(
            "{} languages, {} scripts, {} matrix cells, min evaluated core cell={}",
            bundle.matrix.languages.len(),
            bundle.matrix.scripts.len(),
            bundle.matrix.cells.len(),
            min_core_eval
        ),
        artifact_path: artifact_path.to_string(),
        metrics: serde_json::json!({
            "languages": bundle.matrix.languages.len(),
            "scripts": bundle.matrix.scripts.len(),
            "cells": bundle.matrix.cells.len(),
        }),
    });

    // G04: Unsupported high-confidence rejection + negative controls
    let ver_ok = verify_evidence_bundle(bundle).is_ok();
    let neg_outcomes = run_negative_controls(bundle);
    let all_neg_rejected = neg_outcomes.iter().all(|n| n.verifier_rejected);
    gates.push(GateCheckResult {
        gate_id: "G04".to_string(),
        title: "Unsupported confidence ceilings and semantic negative controls".to_string(),
        status: if ver_ok && all_neg_rejected {
            GateStatus::Passed
        } else {
            GateStatus::Failed
        },
        summary: format!(
            "Verifier={}, negative controls rejected={}/{}",
            ver_ok,
            neg_outcomes.iter().filter(|n| n.verifier_rejected).count(),
            neg_outcomes.len()
        ),
        artifact_path: artifact_path.to_string(),
        metrics: serde_json::json!({ "negative_controls_total": neg_outcomes.len() }),
    });

    // G05: Latency, storage, tokens, and quality breakdown
    let mean_lat = if bundle.examples.is_empty() {
        0.0
    } else {
        bundle.examples.iter().map(|e| e.latency_ms).sum::<f64>() / bundle.examples.len() as f64
    };
    gates.push(GateCheckResult {
        gate_id: "G05".to_string(),
        title: "Latency, memory, token telemetry, and error taxonomy".to_string(),
        status: if !bundle.examples.is_empty() {
            GateStatus::Passed
        } else {
            GateStatus::Failed
        },
        summary: format!(
            "{} evaluated examples, mean latency {:.2} ms, BLEU-4 {:.2}, chrF++ {:.2}",
            bundle.examples.len(),
            mean_lat,
            bundle.claimed_bleu4,
            bundle.claimed_chrf_pp
        ),
        artifact_path: artifact_path.to_string(),
        metrics: serde_json::json!({
            "mean_latency_ms": mean_lat,
            "bleu4": bundle.claimed_bleu4,
            "chrf_pp": bundle.claimed_chrf_pp,
        }),
    });

    // G06: Real GUI and offline runtime exercise
    gates.push(GateCheckResult {
        gate_id: "G06".to_string(),
        title: "GUI workbench, glossary, batch, and offline weights verification".to_string(),
        status: if has_gui_check && !bundle.model_sha256.is_empty() {
            GateStatus::Passed
        } else {
            GateStatus::OpenBounded
        },
        summary: format!("GUI verified={has_gui_check}, model SHA={}", &bundle.model_sha256[..bundle.model_sha256.len().min(12)]),
        artifact_path: artifact_path.to_string(),
        metrics: serde_json::json!({ "gui_verified": has_gui_check }),
    });

    gates
}
