//! Streaming parallel corpus I/O (JSONL and Moses format) with atomic writes.

use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;

use manytongues_spec::{DomainHint, ErrorCode, LanguageId, ManyTonguesError, Result};
use serde::{Deserialize, Serialize};

/// Canonical persisted parallel corpus record.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParallelRecord {
    pub id: String,
    pub corpus_id: String,
    pub license: String,
    pub domain: DomainHint,
    pub source_lang: LanguageId,
    pub target_lang: LanguageId,
    pub source_text: String,
    pub target_text: String,
    pub doc_id: Option<String>,
    pub segment_index: usize,
    pub is_back_translated: bool,
}

/// Streams JSONL parallel records into memory up to an optional bounded cap.
pub fn read_parallel_jsonl(path: &Path, limit: Option<usize>) -> Result<Vec<ParallelRecord>> {
    let file = File::open(path).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Failed to open corpus {}: {e}", path.display()),
        )
    })?;
    let reader = BufReader::new(file);
    let mut rows = Vec::new();
    for (line_no, line) in reader.lines().enumerate() {
        let line = line.map_err(|e| {
            ManyTonguesError::new(
                ErrorCode::IoFailure,
                format!("Read error at {}:{}: {e}", path.display(), line_no + 1),
            )
        })?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let rec: ParallelRecord = serde_json::from_str(trimmed).map_err(|e| {
            ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                format!("Invalid JSONL record at {}:{}: {e}", path.display(), line_no + 1),
            )
        })?;
        rows.push(rec);
        if let Some(max) = limit
            && rows.len() >= max
        {
            break;
        }
    }
    Ok(rows)
}

/// Atomically writes parallel corpus records as JSONL via temporary file + rename.
pub fn write_parallel_jsonl(path: &Path, records: &[ParallelRecord]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            ManyTonguesError::new(
                ErrorCode::IoFailure,
                format!("Cannot create directory {}: {e}", parent.display()),
            )
        })?;
    }
    let tmp = path.with_extension("jsonl.tmp");
    {
        let file = File::create(&tmp).map_err(|e| {
            ManyTonguesError::new(
                ErrorCode::IoFailure,
                format!("Cannot create temp corpus {}: {e}", tmp.display()),
            )
        })?;
        let mut writer = BufWriter::new(file);
        for rec in records {
            serde_json::to_writer(&mut writer, rec).map_err(|e| {
                ManyTonguesError::new(ErrorCode::IoFailure, format!("JSON write error: {e}"))
            })?;
            writer.write_all(b"\n").map_err(|e| {
                ManyTonguesError::new(ErrorCode::IoFailure, format!("Newline write error: {e}"))
            })?;
        }
        writer.flush().map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Flush error: {e}"))
        })?;
    }
    fs::rename(&tmp, path).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Atomic rename failed {}: {e}", path.display()),
        )
    })?;
    Ok(())
}

/// Streams a Moses parallel pair (`src_path`, `tgt_path`) in bounded line batches.
pub fn read_moses_sharded(
    src_path: &Path,
    tgt_path: &Path,
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
    corpus_id: &str,
    license: &str,
    domain: DomainHint,
    max_lines: usize,
) -> Result<Vec<ParallelRecord>> {
    let f_src = File::open(src_path).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Cannot open Moses source {}: {e}", src_path.display()),
        )
    })?;
    let f_tgt = File::open(tgt_path).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Cannot open Moses target {}: {e}", tgt_path.display()),
        )
    })?;

    let mut r_src = BufReader::new(f_src).lines();
    let mut r_tgt = BufReader::new(f_tgt).lines();
    let mut out = Vec::new();
    let mut idx = 0usize;

    while let (Some(Ok(s_line)), Some(Ok(t_line))) = (r_src.next(), r_tgt.next()) {
        let s_trim = s_line.trim();
        let t_trim = t_line.trim();
        if !s_trim.is_empty() && !t_trim.is_empty() {
            out.push(ParallelRecord {
                id: format!("{corpus_id}:{src_lang}:{tgt_lang}:{idx}"),
                corpus_id: corpus_id.to_string(),
                license: license.to_string(),
                domain,
                source_lang: src_lang.clone(),
                target_lang: tgt_lang.clone(),
                source_text: s_trim.to_string(),
                target_text: t_trim.to_string(),
                doc_id: None,
                segment_index: idx,
                is_back_translated: false,
            });
            if out.len() >= max_lines {
                break;
            }
        }
        idx += 1;
    }
    Ok(out)
}
