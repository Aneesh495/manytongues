//! Comprehensive parallel-dataset sanitization and validation checking control chars,
//! HTML markup leakage, script purity against declared language tags, and quarantine hashes.

use std::collections::HashSet;

use manytongues_spec::ScriptCode;
use manytongues_unicode::profile_scripts;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::io::ParallelRecord;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationSummary {
    pub input_count: usize,
    pub kept_count: usize,
    pub dropped_control_or_empty: usize,
    pub dropped_script_mismatch: usize,
    pub dropped_holdout_leakage: usize,
    pub cleaned_records: Vec<ParallelRecord>,
}

/// Strips accidental control bytes (`< 0x20` except tab/space) and decodes basic HTML entities.
pub fn sanitize_parallel_text(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|&c| !c.is_control() || c == ' ')
        .collect();
    cleaned
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn canonical_pair_hash(src: &str, tgt: &str) -> String {
    let mut h = Sha256::new();
    h.update(src.trim().to_lowercase().as_bytes());
    h.update(b"||");
    h.update(tgt.trim().to_lowercase().as_bytes());
    hex::encode(h.finalize())
}

/// Sanitizes and filters a parallel corpus, blocking script-mismatched rows and any exact
/// canonical overlap against quarantined holdout (`dev`/`test`/`unseen_test`) hashes.
pub fn validate_and_sanitize_corpus(
    records: &[ParallelRecord],
    quarantined_holdout_hashes: &HashSet<String>,
) -> ValidationSummary {
    let mut kept = Vec::with_capacity(records.len());
    let mut dropped_control_or_empty = 0usize;
    let mut dropped_script_mismatch = 0usize;
    let mut dropped_holdout_leakage = 0usize;

    for r in records {
        let s_clean = sanitize_parallel_text(&r.source_text);
        let t_clean = sanitize_parallel_text(&r.target_text);
        if s_clean.is_empty() || t_clean.is_empty() {
            dropped_control_or_empty += 1;
            continue;
        }

        let h = canonical_pair_hash(&s_clean, &t_clean);
        if quarantined_holdout_hashes.contains(&h) {
            dropped_holdout_leakage += 1;
            continue;
        }

        // Verify expected script appears when non-Latin target/source is declared
        let src_script = r.source_lang.script();
        let tgt_script = r.target_lang.script();
        let src_prof = profile_scripts(&s_clean);
        let tgt_prof = profile_scripts(&t_clean);
        if (src_script != ScriptCode::Latn
            && src_prof.dominant_script != src_script
            && s_clean.chars().any(|c| c.is_alphabetic()))
            || (tgt_script != ScriptCode::Latn
                && tgt_prof.dominant_script != tgt_script
                && t_clean.chars().any(|c| c.is_alphabetic()))
        {
            dropped_script_mismatch += 1;
            continue;
        }

        let mut updated = r.clone();
        updated.source_text = s_clean;
        updated.target_text = t_clean;
        kept.push(updated);
    }

    ValidationSummary {
        input_count: records.len(),
        kept_count: kept.len(),
        dropped_control_or_empty,
        dropped_script_mismatch,
        dropped_holdout_leakage,
        cleaned_records: kept,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::{DomainHint, LanguageId};

    #[test]
    fn quarantines_holdout_leakage_and_script_mismatch() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let ru = LanguageId::parse("rus_Cyrl").unwrap();

        let leak_hash = canonical_pair_hash("Hello & world", "Привет мир");
        let quarantine = HashSet::from([leak_hash]);

        let rows = vec![
            ParallelRecord {
                id: "1".to_string(),
                corpus_id: "t".to_string(),
                license: "CC-BY-2.0-FR".to_string(),
                domain: DomainHint::General,
                source_lang: en.clone(),
                target_lang: ru.clone(),
                source_text: "Hello &amp; world".to_string(),
                target_text: "Привет мир".to_string(),
                doc_id: None,
                segment_index: 0,
                is_back_translated: false,
            },
            ParallelRecord {
                id: "2".to_string(),
                corpus_id: "t".to_string(),
                license: "CC-BY-2.0-FR".to_string(),
                domain: DomainHint::General,
                source_lang: en.clone(),
                target_lang: ru.clone(),
                source_text: "This is Latin wrongly tagged Russian".to_string(),
                target_text: "Only Latin text here".to_string(),
                doc_id: None,
                segment_index: 1,
                is_back_translated: false,
            },
            ParallelRecord {
                id: "3".to_string(),
                corpus_id: "t".to_string(),
                license: "CC-BY-2.0-FR".to_string(),
                domain: DomainHint::General,
                source_lang: en,
                target_lang: ru,
                source_text: "Valid sample\x07".to_string(),
                target_text: "Действительный пример".to_string(),
                doc_id: None,
                segment_index: 2,
                is_back_translated: false,
            },
        ];

        let summary = validate_and_sanitize_corpus(&rows, &quarantine);
        assert_eq!(summary.dropped_holdout_leakage, 1);
        assert_eq!(summary.dropped_script_mismatch, 1);
        assert_eq!(summary.kept_count, 1);
        assert_eq!(summary.cleaned_records[0].source_text, "Valid sample");
    }
}
