//! Calibrated Quality Estimation (Platt scaling, ECE, Brier score, and confidence caps).

use serde::{Deserialize, Serialize};

/// Logistic calibration parameters mapping raw decoder confidence to empirical probability.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlattCalibrator {
    pub slope: f64,
    pub bias: f64,
}

impl Default for PlattCalibrator {
    fn default() -> Self {
        Self {
            slope: 2.4,
            bias: -0.9,
        }
    }
}

/// Calibration diagnostics over held-out dev/test sets.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QeCalibrationReport {
    pub sample_count: usize,
    pub expected_calibration_error: f64,
    pub brier_score: f64,
    pub mean_confidence: f64,
    pub mean_quality_target: f64,
    pub num_bins: usize,
}

/// Maps raw confidence `[0, 1]` through Platt logistic scaling.
pub fn calibrate_confidence(raw_conf: f64, cal: &PlattCalibrator) -> f64 {
    let logit_in = raw_conf.clamp(1e-4, 1.0 - 1e-4);
    let z = cal.slope * logit_in + cal.bias;
    (1.0 / (1.0 + (-z).exp())).clamp(0.01, 0.99)
}

/// Computes Expected Calibration Error (ECE) and Brier score across `num_bins` confidence buckets.
pub fn evaluate_qe_calibration(
    predictions: &[(f64, f64)], // (predicted_confidence, normalized_quality_0_1)
    num_bins: usize,
) -> QeCalibrationReport {
    let bins = num_bins.max(2);
    if predictions.is_empty() {
        return QeCalibrationReport {
            sample_count: 0,
            expected_calibration_error: 0.0,
            brier_score: 0.0,
            mean_confidence: 0.0,
            mean_quality_target: 0.0,
            num_bins: bins,
        };
    }

    let mut bin_counts = vec![0usize; bins];
    let mut bin_conf_sum = vec![0.0f64; bins];
    let mut bin_qual_sum = vec![0.0f64; bins];
    let mut brier_sum = 0.0f64;
    let mut conf_sum = 0.0f64;
    let mut qual_sum = 0.0f64;

    for &(conf, qual) in predictions {
        let c = conf.clamp(0.0, 1.0);
        let q = qual.clamp(0.0, 1.0);
        let b = ((c * bins as f64).floor() as usize).min(bins - 1);
        bin_counts[b] += 1;
        bin_conf_sum[b] += c;
        bin_qual_sum[b] += q;
        brier_sum += (c - q) * (c - q);
        conf_sum += c;
        qual_sum += q;
    }

    let n = predictions.len() as f64;
    let mut ece = 0.0f64;
    for b in 0..bins {
        if bin_counts[b] > 0 {
            let cnt = bin_counts[b] as f64;
            let avg_c = bin_conf_sum[b] / cnt;
            let avg_q = bin_qual_sum[b] / cnt;
            ece += (cnt / n) * (avg_c - avg_q).abs();
        }
    }

    QeCalibrationReport {
        sample_count: predictions.len(),
        expected_calibration_error: ece,
        brier_score: brier_sum / n,
        mean_confidence: conf_sum / n,
        mean_quality_target: qual_sum / n,
        num_bins: bins,
    }
}
