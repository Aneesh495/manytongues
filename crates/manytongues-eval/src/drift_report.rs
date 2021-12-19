//! Cross-seed variance analyzer and baseline comparison delta summarizer.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedDriftSummary {
    pub seed_count: usize,
    pub mean_chrf: f64,
    pub std_chrf: f64,
    pub min_chrf: f64,
    pub max_chrf: f64,
    pub delta_vs_retrieval_tm: f64,
}

/// Computes mean, standard deviation, min/max across training seeds and gap vs retrieval TM baseline.
pub fn compute_seed_drift(seed_chrfs: &[f64], retrieval_tm_chrf: f64) -> SeedDriftSummary {
    if seed_chrfs.is_empty() {
        return SeedDriftSummary {
            seed_count: 0,
            mean_chrf: 0.0,
            std_chrf: 0.0,
            min_chrf: 0.0,
            max_chrf: 0.0,
            delta_vs_retrieval_tm: 0.0,
        };
    }
    let n = seed_chrfs.len() as f64;
    let mean = seed_chrfs.iter().sum::<f64>() / n;
    let var = seed_chrfs
        .iter()
        .map(|&v| (v - mean) * (v - mean))
        .sum::<f64>()
        / n;
    let min_v = seed_chrfs.iter().copied().fold(f64::INFINITY, f64::min);
    let max_v = seed_chrfs.iter().copied().fold(f64::NEG_INFINITY, f64::max);

    SeedDriftSummary {
        seed_count: seed_chrfs.len(),
        mean_chrf: mean,
        std_chrf: var.sqrt(),
        min_chrf: min_v,
        max_chrf: max_v,
        delta_vs_retrieval_tm: mean - retrieval_tm_chrf,
    }
}
