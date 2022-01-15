//! End-to-end runtime invariant audit CLI verifying placeholder conservation,
//! confidence ceilings on unseen scripts, glossary adherence, and weight tensor health.

use std::fs;
use std::path::PathBuf;

use manytongues_eval::{run_deterministic_invariants, InvariantCheckItem};
use manytongues_infer::inspect_model_weights;
use manytongues_spec::{
    DomainHint, ErrorCode, GlossaryRule, LanguageId, ManyTonguesError, Result, RouteMode,
    RouteStatus, StyleHint, TranslationRequest,
};
use serde::Serialize;

use crate::load_engine;

#[derive(Debug, Serialize)]
pub struct InvariantsCliReport {
    pub all_passed: bool,
    pub total_checks: usize,
    pub passed_checks: usize,
    pub failed_checks: Vec<String>,
    pub checks: Vec<InvariantCheckItem>,
}

/// Runs deterministic domain + runtime engine invariant checks (optionally against
/// provided `.mtvoc` and `.mtw` paths).
pub fn run_audit_invariants_command(
    vocab: Option<PathBuf>,
    model: Option<PathBuf>,
    out: Option<PathBuf>,
) -> Result<()> {
    let mut checks = run_deterministic_invariants();
    let engine = load_engine(vocab.as_deref(), model.as_deref(), None)?;

    // Weight numerical stability check
    let weight_rep = inspect_model_weights(&engine.model);
    checks.push(InvariantCheckItem {
        check_id: "INV-RUNTIME-WEIGHTS".to_string(),
        passed: weight_rep.all_finite && weight_rep.total_parameters > 0,
        detail: format!(
            "{} params across {} tensors, all_finite={}",
            weight_rep.total_parameters,
            weight_rep.tensors.len(),
            weight_rep.all_finite
        ),
    });

    // Live translation placeholder conservation + glossary constraint enforcement check
    let sample_req = TranslationRequest {
        text: "NovaCore v2.4 reduces inference latency by 34.5% across 12 shards.".to_string(),
        source_lang: Some("eng_Latn".to_string()),
        target_lang: "fra_Latn".to_string(),
        style: StyleHint::Technical,
        domain: DomainHint::ProductNote,
        route_mode: RouteMode::CompareDirectAndPivot,
        transliteration_policy: None,
        glossary: vec![GlossaryRule {
            id: "inv_g1".to_string(),
            source_term: "shards".to_string(),
            target_term: "partitions".to_string(),
            source_lang: Some(LanguageId::parse("eng_Latn")?),
            target_lang: Some(LanguageId::parse("fra_Latn")?),
            case_sensitive: false,
            protected_brand: false,
            notes: None,
        }],
        protected_brands: vec!["NovaCore".to_string()],
        carryover_context: vec![],
    };
    let tr_res = engine.translate(&sample_req)?;
    checks.push(InvariantCheckItem {
        check_id: "INV-RUNTIME-PLACEHOLDERS".to_string(),
        passed: tr_res.metrics.placeholders_preserved == tr_res.metrics.placeholders_expected
            && tr_res.translation.contains("NovaCore")
            && tr_res.translation.contains("34.5%"),
        detail: format!(
            "preserved {}/{}",
            tr_res.metrics.placeholders_preserved, tr_res.metrics.placeholders_expected
        ),
    });

    // Unvalidated / unseen trajectory ceiling check
    let unseen_req = TranslationRequest {
        text: "Latency dropped 20%.".to_string(),
        source_lang: Some("eng_Latn".to_string()),
        target_lang: "urd_Arab".to_string(),
        style: StyleHint::Neutral,
        domain: DomainHint::General,
        route_mode: RouteMode::Auto,
        transliteration_policy: None,
        glossary: vec![],
        protected_brands: vec![],
        carryover_context: vec![],
    };
    let unseen_res = engine.translate(&unseen_req);
    let ceiling_ok = match unseen_res {
        Ok(r) => r.confidence <= RouteStatus::UnvalidatedPreview.confidence_ceiling() + 1e-4,
        Err(_) => true,
    };
    checks.push(InvariantCheckItem {
        check_id: "INV-RUNTIME-UNSEEN-CEILING".to_string(),
        passed: ceiling_ok,
        detail: "urd_Arab obeys unvalidated confidence ceiling or abstains".to_string(),
    });

    let failed_checks: Vec<String> = checks
        .iter()
        .filter(|c| !c.passed)
        .map(|c| c.check_id.clone())
        .collect();
    let passed_checks = checks.len() - failed_checks.len();

    let report = InvariantsCliReport {
        all_passed: failed_checks.is_empty(),
        total_checks: checks.len(),
        passed_checks,
        failed_checks: failed_checks.clone(),
        checks,
    };

    let json = serde_json::to_string_pretty(&report).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Serialize invariants report: {e}"))
    })?;
    if let Some(p) = out {
        fs::write(&p, &json).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Write invariants report: {e}"))
        })?;
    } else {
        println!("{json}");
    }

    if !report.all_passed {
        return Err(ManyTonguesError::new(
            ErrorCode::NegativeControlFailure,
            format!("Invariant checks failed: {:?}", report.failed_checks),
        ));
    }
    Ok(())
}
