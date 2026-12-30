//! Stratified language-pair corpus rebalancer computing temperature-scaled sampling
//! probabilities and deterministic capped training mixes across resource trajectories.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::io::ParallelRecord;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairSamplingAllocation {
    pub pair: String,
    pub raw_count: usize,
    pub target_weight: f64,
    pub allocated_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RebalancePlanReport {
    pub temperature: f64,
    pub total_input_records: usize,
    pub total_output_records: usize,
    pub allocations: Vec<PairSamplingAllocation>,
}

/// Computes `p_i proportional to N_i^(1/T)` target sampling weights across directed pairs.
pub fn compute_temperature_pair_weights(
    pair_counts: &BTreeMap<String, usize>,
    temperature: f64,
) -> BTreeMap<String, f64> {
    let t = temperature.max(0.1);
    let inv_t = 1.0 / t;
    // Divide by the largest count, a common factor which cancels on
    // normalization. At least one raw weight is exactly one, even for cold
    // temperatures and many equally sized strata.
    let max_count = pair_counts.values().copied().max().unwrap_or(1).max(1);
    let mut raw_weights = BTreeMap::new();
    let mut sum_w = 0.0_f64;

    for (pair, &cnt) in pair_counts {
        let freq = (cnt.max(1) as f64) / (max_count as f64);
        let w = freq.powf(inv_t);
        sum_w += w;
        raw_weights.insert(pair.clone(), w);
    }

    let denom = sum_w.max(1.0);
    raw_weights
        .into_iter()
        .map(|(k, w)| (k, w / denom))
        .collect()
}

/// Deterministically rebalances parallel records toward temperature-annealed quotas,
/// capping dominant pairs at `max_per_pair` and cyclically upsampling sparse pairs up to `min_per_pair`.
pub fn rebalance_parallel_records(
    records: &[ParallelRecord],
    temperature: f64,
    min_per_pair: usize,
    max_per_pair: usize,
) -> (Vec<ParallelRecord>, RebalancePlanReport) {
    let mut by_pair: BTreeMap<String, Vec<&ParallelRecord>> = BTreeMap::new();
    for r in records {
        let pk = format!("{}->{}", r.source_lang, r.target_lang);
        by_pair.entry(pk).or_default().push(r);
    }

    let counts: BTreeMap<String, usize> = by_pair.iter().map(|(k, v)| (k.clone(), v.len())).collect();
    let weights = compute_temperature_pair_weights(&counts, temperature);
    let total_budget = records.len().max(by_pair.len() * min_per_pair);

    let mut out = Vec::new();
    let mut allocations = Vec::with_capacity(by_pair.len());

    for (pair, rows) in by_pair {
        let w = weights.get(&pair).copied().unwrap_or(0.0);
        let desired = ((w * total_budget as f64).round() as usize)
            .clamp(min_per_pair, max_per_pair.max(min_per_pair));
        let mut taken = 0usize;
        if !rows.is_empty() {
            for i in 0..desired {
                out.push(rows[i % rows.len()].clone());
                taken += 1;
            }
        }
        allocations.push(PairSamplingAllocation {
            pair,
            raw_count: rows.len(),
            target_weight: w,
            allocated_count: taken,
        });
    }

    let report = RebalancePlanReport {
        temperature,
        total_input_records: records.len(),
        total_output_records: out.len(),
        allocations,
    };
    (out, report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::{DomainHint, LanguageId};

    #[test]
    fn cold_temperature_weights_normalize_for_many_equal_pairs() {
        let counts: BTreeMap<String, usize> = (0..64)
            .map(|i| (format!("pair-{i}"), 100))
            .collect();
        let weights = compute_temperature_pair_weights(&counts, 0.1);
        assert!((weights.values().sum::<f64>() - 1.0).abs() < 1e-12);
        for weight in weights.values() {
            assert!((*weight - 1.0 / 64.0).abs() < 1e-14);
        }
        let unequal = BTreeMap::from([("a".into(), 1usize), ("b".into(), 2usize)]);
        let weights = compute_temperature_pair_weights(&unequal, 0.1);
        assert!((weights["a"] - 1.0 / 1025.0).abs() < 1e-14);
        assert!((weights["b"] - 1024.0 / 1025.0).abs() < 1e-14);
        assert!(compute_temperature_pair_weights(&BTreeMap::new(), 0.1).is_empty());
    }

    #[test]
    fn rebalances_high_and_low_resource_pairs_via_temperature() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let hi = LanguageId::parse("hin_Deva").unwrap();

        let make_rec = |id: usize, tgt: &LanguageId| ParallelRecord {
            id: format!("id_{id}"),
            corpus_id: "t".to_string(),
            license: "CC-BY-2.0-FR".to_string(),
            domain: DomainHint::General,
            source_lang: en.clone(),
            target_lang: tgt.clone(),
            source_text: format!("Hello {id}"),
            target_text: format!("Target {id}"),
            doc_id: None,
            segment_index: id,
            is_back_translated: false,
        };

        let mut rows = Vec::new();
        for i in 0..40 {
            rows.push(make_rec(i, &fr));
        }
        for i in 0..4 {
            rows.push(make_rec(100 + i, &hi));
        }

        let (balanced, report) = rebalance_parallel_records(&rows, 2.2, 8, 25);
        assert!(!balanced.is_empty());
        let hi_alloc = report
            .allocations
            .iter()
            .find(|a| a.pair == "eng_Latn->hin_Deva")
            .unwrap();
        let fr_alloc = report
            .allocations
            .iter()
            .find(|a| a.pair == "eng_Latn->fra_Latn")
            .unwrap();
        assert!(hi_alloc.allocated_count >= 8);
        assert!(fr_alloc.allocated_count <= 25);
    }
}
