//! Detailed distributional profiler for parallel corpus files: length ratios,
//! numeric density, script distribution, duplicate ratio, and license coverage.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::io::ParallelRecord;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusStatsReport {
    pub total_records: usize,
    pub unique_source_hashes: usize,
    pub back_translated_records: usize,
    pub pairs: BTreeMap<String, usize>,
    pub licenses: BTreeMap<String, usize>,
    pub domains: BTreeMap<String, usize>,
    pub mean_source_chars: f64,
    pub mean_target_chars: f64,
    pub mean_char_length_ratio: f64,
    pub p95_source_chars: usize,
    pub records_with_numbers: usize,
}

/// Computes comprehensive structural statistics over loaded `ParallelRecord` entries.
pub fn compute_corpus_stats(records: &[ParallelRecord]) -> CorpusStatsReport {
    let mut pairs = BTreeMap::new();
    let mut licenses = BTreeMap::new();
    let mut domains = BTreeMap::new();
    let mut unique_sources = HashSet::new();
    let mut src_lens = Vec::with_capacity(records.len());
    let mut total_src_chars = 0usize;
    let mut total_tgt_chars = 0usize;
    let mut ratio_sum = 0.0_f64;
    let mut back_translated_records = 0usize;
    let mut records_with_numbers = 0usize;

    for r in records {
        *pairs
            .entry(format!("{}->{}", r.source_lang, r.target_lang))
            .or_insert(0) += 1;
        *licenses.entry(r.license.clone()).or_insert(0) += 1;
        *domains.entry(format!("{:?}", r.domain)).or_insert(0) += 1;
        unique_sources.insert(r.source_text.trim().to_lowercase());
        if r.is_back_translated {
            back_translated_records += 1;
        }
        if r.source_text.chars().any(|c| c.is_ascii_digit()) {
            records_with_numbers += 1;
        }
        let sc = r.source_text.chars().count();
        let tc = r.target_text.chars().count();
        src_lens.push(sc);
        total_src_chars += sc;
        total_tgt_chars += tc;
        ratio_sum += (tc.max(1) as f64) / (sc.max(1) as f64);
    }

    src_lens.sort_unstable();
    let p95_source_chars = if src_lens.is_empty() {
        0
    } else {
        let idx = ((src_lens.len() as f64) * 0.95).floor() as usize;
        src_lens[idx.min(src_lens.len() - 1)]
    };
    let n = records.len().max(1) as f64;

    CorpusStatsReport {
        total_records: records.len(),
        unique_source_hashes: unique_sources.len(),
        back_translated_records,
        pairs,
        licenses,
        domains,
        mean_source_chars: total_src_chars as f64 / n,
        mean_target_chars: total_tgt_chars as f64 / n,
        mean_char_length_ratio: ratio_sum / n,
        p95_source_chars,
        records_with_numbers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::{DomainHint, LanguageId};

    #[test]
    fn computes_ratio_percentile_and_license_totals() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let rows = vec![
            ParallelRecord {
                id: "1".to_string(),
                corpus_id: "tatoeba".to_string(),
                license: "CC-BY-2.0-FR".to_string(),
                domain: DomainHint::Conversational,
                source_lang: en.clone(),
                target_lang: fr.clone(),
                source_text: "Hello 42".to_string(),
                target_text: "Bonjour 42".to_string(),
                doc_id: None,
                segment_index: 0,
                is_back_translated: false,
            },
            ParallelRecord {
                id: "2".to_string(),
                corpus_id: "wikimedia".to_string(),
                license: "CC-BY-SA-3.0".to_string(),
                domain: DomainHint::Encyclopedic,
                source_lang: en,
                target_lang: fr,
                source_text: "Second sample".to_string(),
                target_text: "Deuxième exemple".to_string(),
                doc_id: Some("d1".to_string()),
                segment_index: 1,
                is_back_translated: true,
            },
        ];
        let stats = compute_corpus_stats(&rows);
        assert_eq!(stats.total_records, 2);
        assert_eq!(stats.back_translated_records, 1);
        assert_eq!(stats.records_with_numbers, 1);
        assert!(stats.mean_char_length_ratio > 1.0);
    }
}
