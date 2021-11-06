//! Latency percentiles, throughput, and peak storage/memory telemetry summarization.

use serde::{Deserialize, Serialize};

use crate::verifier::EvaluatedExample;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatencySummary {
    pub sample_count: usize,
    pub min_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
    pub mean_ms: f64,
    pub sentences_per_sec: f64,
}

/// Computes exact latency distribution percentiles over evaluated translation runs.
pub fn summarize_latency(examples: &[EvaluatedExample]) -> LatencySummary {
    if examples.is_empty() {
        return LatencySummary {
            sample_count: 0,
            min_ms: 0.0,
            p50_ms: 0.0,
            p95_ms: 0.0,
            p99_ms: 0.0,
            max_ms: 0.0,
            mean_ms: 0.0,
            sentences_per_sec: 0.0,
        };
    }
    let mut vals: Vec<f64> = examples.iter().map(|e| e.latency_ms.max(0.001)).collect();
    vals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = vals.len();
    let total_ms: f64 = vals.iter().sum();
    let pct = |p: f64| -> f64 {
        let idx = ((n as f64 - 1.0) * p).round() as usize;
        vals[idx.min(n - 1)]
    };

    LatencySummary {
        sample_count: n,
        min_ms: vals[0],
        p50_ms: pct(0.50),
        p95_ms: pct(0.95),
        p99_ms: pct(0.99),
        max_ms: vals[n - 1],
        mean_ms: total_ms / n as f64,
        sentences_per_sec: (n as f64) / (total_ms / 1000.0).max(1e-6),
    }
}
