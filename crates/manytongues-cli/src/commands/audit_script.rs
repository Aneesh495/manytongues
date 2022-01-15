//! Script, orthographic, confusable-homoglyph, and punctuation hygiene auditor CLI
//! scanning JSONL parallel corpora or raw text documents across all 17 tracked codes.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use manytongues_corpus::read_parallel_jsonl;
use manytongues_spec::{ErrorCode, LanguageId, ManyTonguesError, Result};
use manytongues_unicode::{
    audit_orthographic_compliance, detect_confusables, profile_scripts,
    repair_spacing_punctuation,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ScriptAuditCliReport {
    pub records_scanned: usize,
    pub script_purity_mean: f64,
    pub records_with_confusables: usize,
    pub records_needing_punctuation_repair: usize,
    pub language_counts: BTreeMap<String, usize>,
    pub sample_findings: Vec<String>,
}

/// Runs multi-script Unicode, confusable, and orthographic compliance checks on a JSONL corpus
/// or inline probe text.
pub fn run_audit_script_command(
    corpus: Option<PathBuf>,
    text: Option<String>,
    lang: String,
    limit: usize,
    out: Option<PathBuf>,
) -> Result<()> {
    let mut pairs: Vec<(LanguageId, String)> = Vec::new();
    if let Some(cpath) = corpus {
        let recs = read_parallel_jsonl(&cpath, Some(limit))?;
        for r in recs {
            pairs.push((r.source_lang, r.source_text));
            pairs.push((r.target_lang, r.target_text));
        }
    } else if let Some(t) = text {
        let lid = LanguageId::parse(&lang)?;
        pairs.push((lid, t));
    } else {
        return Err(ManyTonguesError::new(
            ErrorCode::InvalidConfig,
            "Provide either --corpus <path> or --text <string> for audit-script",
        ));
    }

    let mut purity_sum = 0.0_f64;
    let mut confusable_hits = 0usize;
    let mut punct_repairs = 0usize;
    let mut language_counts = BTreeMap::new();
    let mut sample_findings = Vec::new();

    for (lid, body) in &pairs {
        *language_counts.entry(lid.0.clone()).or_insert(0) += 1;
        let ortho = audit_orthographic_compliance(body, lid);
        purity_sum += f64::from(ortho.script_purity);

        let confs = detect_confusables(body, &[]);
        if !confs.is_empty() {
            confusable_hits += 1;
            if sample_findings.len() < 12 {
                sample_findings.push(format!(
                    "[confusable:{}] {} confusable span(s) in '{}'",
                    lid.0,
                    confs.len(),
                    body.chars().take(64).collect::<String>()
                ));
            }
        }

        let repaired = repair_spacing_punctuation(body, lid);
        if !repaired.rules_applied.is_empty() {
            punct_repairs += 1;
            if sample_findings.len() < 12 {
                sample_findings.push(format!(
                    "[typography:{}] rules {:?} on '{}'",
                    lid.0,
                    repaired.rules_applied,
                    body.chars().take(64).collect::<String>()
                ));
            }
        }

        let _profile = profile_scripts(body);
    }

    let report = ScriptAuditCliReport {
        records_scanned: pairs.len(),
        script_purity_mean: purity_sum / pairs.len().max(1) as f64,
        records_with_confusables: confusable_hits,
        records_needing_punctuation_repair: punct_repairs,
        language_counts,
        sample_findings,
    };

    let json = serde_json::to_string_pretty(&report).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Serialize audit report: {e}"))
    })?;
    if let Some(p) = out {
        fs::write(&p, &json).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Write audit report: {e}"))
        })?;
    } else {
        println!("{json}");
    }
    Ok(())
}
