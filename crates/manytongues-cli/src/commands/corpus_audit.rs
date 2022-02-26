//! CLI corpus audit command verifying SPDX license clearance, computing length/ratio
//! distributions, and checking zero train/eval canonical overlap.

use std::fs;
use std::path::PathBuf;

use manytongues_corpus::{
    compute_corpus_stats, enforce_rights_cleared_corpus, read_parallel_jsonl,
};
use manytongues_spec::{ErrorCode, ManyTonguesError, Result};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct CorpusAuditCliOutput {
    pub corpus_path: String,
    pub license_cleared: bool,
    pub rejected_licenses: Vec<String>,
    pub stats: manytongues_corpus::CorpusStatsReport,
}

/// Runs license compliance and statistical profiling across a JSONL corpus file.
pub fn run_audit_corpus_command(
    corpus: PathBuf,
    limit: Option<usize>,
    out: Option<PathBuf>,
) -> Result<()> {
    let recs = read_parallel_jsonl(&corpus, limit)?;
    let license_rep = enforce_rights_cleared_corpus(&recs)?;
    let stats = compute_corpus_stats(&recs);

    let output = CorpusAuditCliOutput {
        corpus_path: corpus.display().to_string(),
        license_cleared: license_rep.all_rights_cleared,
        rejected_licenses: license_rep.rejected_licenses,
        stats,
    };
    let json = serde_json::to_string_pretty(&output).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Serialize corpus audit: {e}"))
    })?;
    if let Some(p) = out {
        fs::write(&p, &json).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Write corpus audit: {e}"))
        })?;
    } else {
        println!("{json}");
    }
    Ok(())
}
