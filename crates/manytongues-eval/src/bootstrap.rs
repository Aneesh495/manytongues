//! Paired bootstrap resampling for confidence intervals and statistical significance
//! between two translation systems (e.g., direct vs pivot or multilingual vs baseline).

use serde::{Deserialize, Serialize};

use crate::metrics::compute_chrf_pp;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootstrapComparison {
    pub sample_count: usize,
    pub resamples: usize,
    pub system_a_mean_chrf: f64,
    pub system_b_mean_chrf: f64,
    pub delta_mean: f64,
    pub delta_ci95_low: f64,
    pub delta_ci95_high: f64,
    pub p_value_a_beats_b: f64,
}

/// Runs deterministic paired bootstrap resampling on sentence-level chrF++ scores.
pub fn paired_bootstrap_chrf(
    system_a: &[(String, String)], // (hyp_a, ref)
    system_b: &[(String, String)], // (hyp_b, ref)
    resamples: usize,
    seed: u64,
) -> BootstrapComparison {
    let n = system_a.len().min(system_b.len());
    if n == 0 {
        return BootstrapComparison {
            sample_count: 0,
            resamples: 0,
            system_a_mean_chrf: 0.0,
            system_b_mean_chrf: 0.0,
            delta_mean: 0.0,
            delta_ci95_low: 0.0,
            delta_ci95_high: 0.0,
            p_value_a_beats_b: 1.0,
        };
    }

    let scores_a: Vec<f64> = system_a[..n]
        .iter()
        .map(|p| compute_chrf_pp(std::slice::from_ref(p)))
        .collect();
    let scores_b: Vec<f64> = system_b[..n]
        .iter()
        .map(|p| compute_chrf_pp(std::slice::from_ref(p)))
        .collect();

    let mean_a = scores_a.iter().sum::<f64>() / n as f64;
    let mean_b = scores_b.iter().sum::<f64>() / n as f64;

    let mut state = seed ^ 0x9E3779B97F4A7C15;
    if state == 0 {
        state = 1;
    }
    let k = resamples.max(100);
    let mut deltas = Vec::with_capacity(k);
    let mut wins_a = 0usize;

    for _ in 0..k {
        let mut sum_d = 0.0f64;
        for _ in 0..n {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let idx = (state as usize) % n;
            sum_d += scores_a[idx] - scores_b[idx];
        }
        let d = sum_d / n as f64;
        if d > 0.0 {
            wins_a += 1;
        }
        deltas.push(d);
    }

    deltas.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let low_idx = ((k as f64) * 0.025).floor() as usize;
    let high_idx = (((k as f64) * 0.975).ceil() as usize).min(k - 1);
    let p_val = 1.0 - (wins_a as f64 / k as f64);

    BootstrapComparison {
        sample_count: n,
        resamples: k,
        system_a_mean_chrf: mean_a,
        system_b_mean_chrf: mean_b,
        delta_mean: mean_a - mean_b,
        delta_ci95_low: deltas[low_idx],
        delta_ci95_high: deltas[high_idx],
        p_value_a_beats_b: p_val.clamp(0.0, 1.0),
    }
}
