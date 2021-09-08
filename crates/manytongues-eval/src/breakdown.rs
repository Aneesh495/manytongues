//! Granular evaluation breakdown by language, sentence length bucket, domain, and latency percentiles.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::metrics::{compute_chrf_pp, compute_corpus_bleu, compute_numeric_preservation};
use crate::verifier::EvaluatedExample;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BucketMetrics {
    pub count: usize,
    pub bleu4: f64,
    pub chrf_pp: f64,
    pub numeric_preservation: f64,
    pub p50_latency_ms: f64,
    pub p95_latency_ms: f64,
    pub mean_confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GranularBreakdownReport {
    pub by_target_language: BTreeMap<String, BucketMetrics>,
    pub by_length_bucket: BTreeMap<String, BucketMetrics>,
    pub by_route_type: BTreeMap<String, BucketMetrics>,
}

/// Computes breakdown metrics across target language, sentence length tier, and direct vs pivot routing.
pub fn compute_granular_breakdown(examples: &[EvaluatedExample]) -> GranularBreakdownReport {
    let mut by_tgt: BTreeMap<String, Vec<&EvaluatedExample>> = BTreeMap::new();
    let mut by_len: BTreeMap<String, Vec<&EvaluatedExample>> = BTreeMap::new();
    let mut by_route: BTreeMap<String, Vec<&EvaluatedExample>> = BTreeMap::new();

    for ex in examples {
        by_tgt.entry(ex.target_lang.0.clone()).or_default().push(ex);

        let words = ex.source_text.split_whitespace().count();
        let len_key = if words <= 10 {
            "short_1_10"
        } else if words <= 25 {
            "medium_11_25"
        } else {
            "long_26_plus"
        };
        by_len.entry(len_key.to_string()).or_default().push(ex);

        let route_key = if ex.is_pivot { "pivot" } else { "direct" };
        by_route.entry(route_key.to_string()).or_default().push(ex);
    }

    GranularBreakdownReport {
        by_target_language: summarize_groups(by_tgt),
        by_length_bucket: summarize_groups(by_len),
        by_route_type: summarize_groups(by_route),
    }
}

fn summarize_groups(groups: BTreeMap<String, Vec<&EvaluatedExample>>) -> BTreeMap<String, BucketMetrics> {
    let mut out = BTreeMap::new();
    for (k, rows) in groups {
        let hr: Vec<_> = rows
            .iter()
            .map(|r| (r.hypothesis_text.clone(), r.reference_text.clone()))
            .collect();
        let sh: Vec<_> = rows
            .iter()
            .map(|r| (r.source_text.clone(), r.hypothesis_text.clone()))
            .collect();
        let mut lats: Vec<f64> = rows.iter().map(|r| r.latency_ms).collect();
        lats.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let p50 = lats.get(lats.len() / 2).copied().unwrap_or(0.0);
        let p95 = lats
            .get(((lats.len() as f64) * 0.95).floor() as usize)
            .copied()
            .unwrap_or(p50);
        let mean_conf = rows.iter().map(|r| f64::from(r.confidence)).sum::<f64>()
            / rows.len().max(1) as f64;

        out.insert(
            k,
            BucketMetrics {
                count: rows.len(),
                bleu4: compute_corpus_bleu(&hr),
                chrf_pp: compute_chrf_pp(&hr),
                numeric_preservation: compute_numeric_preservation(&sh),
                p50_latency_ms: p50,
                p95_latency_ms: p95,
                mean_confidence: mean_conf,
            },
        );
    }
    out
}
