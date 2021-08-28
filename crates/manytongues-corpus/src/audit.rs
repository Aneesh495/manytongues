//! Corpus balance diagnostics (Gini inequality, length buckets, domain mix)
//! and back-translation round-trip quality filtering.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::io::ParallelRecord;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusAuditReport {
    pub total_records: usize,
    pub distinct_pairs: usize,
    pub back_translated_count: usize,
    pub pair_balance_gini: f64,
    pub domain_counts: BTreeMap<String, usize>,
    pub length_buckets: BTreeMap<String, usize>,
    pub license_counts: BTreeMap<String, usize>,
}

/// Audits corpus balance across language pairs, domains, length tiers, and licenses.
pub fn audit_corpus_balance(records: &[ParallelRecord]) -> CorpusAuditReport {
    let mut pair_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut domain_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut length_buckets: BTreeMap<String, usize> = BTreeMap::new();
    let mut license_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut bt_count = 0usize;

    for r in records {
        *pair_counts
            .entry(format!("{}->{}", r.source_lang, r.target_lang))
            .or_insert(0) += 1;
        *domain_counts.entry(format!("{:?}", r.domain)).or_insert(0) += 1;
        *license_counts.entry(r.license.clone()).or_insert(0) += 1;
        if r.is_back_translated {
            bt_count += 1;
        }
        let words = r.source_text.split_whitespace().count();
        let bucket = if words <= 10 {
            "short_1_10"
        } else if words <= 25 {
            "medium_11_25"
        } else {
            "long_26_plus"
        };
        *length_buckets.entry(bucket.to_string()).or_insert(0) += 1;
    }

    let gini = compute_gini(&pair_counts.values().copied().collect::<Vec<_>>());
    CorpusAuditReport {
        total_records: records.len(),
        distinct_pairs: pair_counts.len(),
        back_translated_count: bt_count,
        pair_balance_gini: gini,
        domain_counts,
        length_buckets,
        license_counts,
    }
}

fn compute_gini(values: &[usize]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let n = sorted.len() as f64;
    let sum: f64 = sorted.iter().map(|&v| v as f64).sum();
    if sum == 0.0 {
        return 0.0;
    }
    let weighted: f64 = sorted
        .iter()
        .enumerate()
        .map(|(i, &v)| ((i + 1) as f64) * (v as f64))
        .sum();
    (2.0 * weighted) / (n * sum) - (n + 1.0) / n
}
