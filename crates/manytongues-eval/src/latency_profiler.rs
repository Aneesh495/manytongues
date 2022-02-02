//! Runtime quantile latency and token-throughput profiler across length bands
//! with deterministic percentile estimation (`p50`, `p90`, `p95`, `p99`).

use serde::{Deserialize, Serialize};

use crate::verifier::EvaluatedExample;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatencyProfileReport {
    pub sample_count: usize,
    pub mean_ms: f64,
    pub p50_ms: f64,
    pub p90_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub segments_per_sec: f64,
    pub meets_p95_budget: bool,
    pub p95_budget_ms: f64,
}

fn quantile(sorted: &[f64], q: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() as f64 - 1.0) * q.clamp(0.0, 1.0)).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

/// Profiles latency distribution over evaluated examples against a target p95 SLA in ms.
pub fn profile_latency_distribution(
    examples: &[EvaluatedExample],
    p95_budget_ms: f64,
) -> LatencyProfileReport {
    let mut vals: Vec<f64> = examples.iter().map(|e| e.latency_ms.max(0.01)).collect();
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let total_ms: f64 = vals.iter().sum();
    let mean_ms = if vals.is_empty() {
        0.0
    } else {
        total_ms / vals.len() as f64
    };
    let p50_ms = quantile(&vals, 0.50);
    let p90_ms = quantile(&vals, 0.90);
    let p95_ms = quantile(&vals, 0.95);
    let p99_ms = quantile(&vals, 0.99);
    let max_ms = vals.last().copied().unwrap_or(0.0);
    let segments_per_sec = if total_ms > 0.0 {
        (vals.len() as f64 * 1000.0) / total_ms
    } else {
        0.0
    };

    LatencyProfileReport {
        sample_count: vals.len(),
        mean_ms,
        p50_ms,
        p90_ms,
        p95_ms,
        p99_ms,
        max_ms,
        segments_per_sec,
        meets_p95_budget: p95_ms <= p95_budget_ms,
        p95_budget_ms,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::{LanguageId, RouteStatus};

    #[test]
    fn computes_quantiles_and_throughput() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let items: Vec<EvaluatedExample> = (1..=20)
            .map(|i| EvaluatedExample {
                id: format!("e{i}"),
                source_lang: en.clone(),
                target_lang: fr.clone(),
                source_text: "hi".to_string(),
                hypothesis_text: "salut".to_string(),
                reference_text: "salut".to_string(),
                status: RouteStatus::ValidatedDirect,
                confidence: 0.9,
                is_pivot: false,
                latency_ms: i as f64 * 4.0,
            })
            .collect();
        let rep = profile_latency_distribution(&items, 100.0);
        assert_eq!(rep.sample_count, 20);
        assert!(rep.p50_ms < rep.p95_ms);
        assert!(rep.meets_p95_budget);
    }
}
