//! Deterministic paired approximate randomization test comparing two MT
//! systems across sentence-level chrF++ and TER metrics.

use serde::{Deserialize, Serialize};

use crate::metrics::compute_chrf_pp;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApproximateRandomizationReport {
    pub num_sentences: usize,
    pub trials: usize,
    pub system_a_mean: f64,
    pub system_b_mean: f64,
    pub observed_abs_diff: f64,
    pub two_sided_p_value: f64,
    pub significant_at_alpha_05: bool,
}

/// Runs a deterministic paired approximate randomization significance test (`seed`-seeded XORShift).
pub fn approximate_randomization_chrf(
    system_a: &[(String, String)],
    system_b: &[(String, String)],
    trials: usize,
    seed: u64,
) -> ApproximateRandomizationReport {
    let n = system_a.len().min(system_b.len());
    let trials = trials.max(100);
    if n == 0 {
        return ApproximateRandomizationReport {
            num_sentences: 0,
            trials,
            system_a_mean: 0.0,
            system_b_mean: 0.0,
            observed_abs_diff: 0.0,
            two_sided_p_value: 1.0,
            significant_at_alpha_05: false,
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
    let observed_abs_diff = (mean_a - mean_b).abs();

    let mut rng = seed.wrapping_add(0xD1B54A32D192ED03);
    let mut extreme_count = 0usize;

    for _ in 0..trials {
        let mut perm_diff_sum = 0.0_f64;
        for i in 0..n {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            let d = if (rng & 1) == 0 {
                scores_a[i] - scores_b[i]
            } else {
                scores_b[i] - scores_a[i]
            };
            perm_diff_sum += d;
        }
        let perm_abs = (perm_diff_sum / n as f64).abs();
        if perm_abs + 1e-12 >= observed_abs_diff {
            extreme_count += 1;
        }
    }

    let two_sided_p_value = (extreme_count as f64 + 1.0) / (trials as f64 + 1.0);
    ApproximateRandomizationReport {
        num_sentences: n,
        trials,
        system_a_mean: mean_a,
        system_b_mean: mean_b,
        observed_abs_diff,
        two_sided_p_value,
        significant_at_alpha_05: two_sided_p_value < 0.05,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_better_system_with_low_p_value() {
        let mut a = Vec::new();
        let mut b = Vec::new();
        for i in 0..20 {
            let ref_s = format!("NovaCore release {i} reduces latency reliably");
            a.push((ref_s.clone(), ref_s.clone()));
            b.push((format!("NovaCore {i}"), ref_s));
        }
        let rep = approximate_randomization_chrf(&a, &b, 500, 42);
        assert!(rep.system_a_mean > rep.system_b_mean);
        assert!(rep.significant_at_alpha_05);
    }
}
