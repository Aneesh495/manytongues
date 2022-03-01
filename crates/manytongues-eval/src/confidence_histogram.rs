//! Confidence distribution bucketing and selective-abstention Risk-Coverage curve
//! quantifying how gating low-confidence predictions raises retained translation quality.

use serde::{Deserialize, Serialize};

use crate::metrics::compute_chrf_pp;
use crate::verifier::EvaluatedExample;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskCoveragePoint {
    pub coverage: f64,
    pub retained_count: usize,
    pub min_confidence_threshold: f64,
    pub retained_mean_chrf: f64,
    pub selective_risk: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfidenceHistogramBin {
    pub bin_start: f64,
    pub bin_end: f64,
    pub count: usize,
    pub mean_chrf: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectivePredictionSummary {
    pub total_examples: usize,
    pub histogram: Vec<ConfidenceHistogramBin>,
    pub risk_coverage_curve: Vec<RiskCoveragePoint>,
    pub area_under_risk_coverage: f64,
}

/// Evaluates selective-abstention risk-coverage trade-offs at decile coverage thresholds
/// (`100%, 90%, ..., 20%`) and populates a 5-bin confidence histogram.
pub fn compute_risk_coverage_curve(examples: &[EvaluatedExample]) -> SelectivePredictionSummary {
    let mut scored: Vec<(f64, f64)> = examples
        .iter()
        .map(|ex| {
            let chrf = compute_chrf_pp(&[(ex.hypothesis_text.clone(), ex.reference_text.clone())]);
            (f64::from(ex.confidence), chrf)
        })
        .collect();

    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));

    let num_bins = 5usize;
    let mut histogram = Vec::with_capacity(num_bins);
    for b in 0..num_bins {
        let lo = (b as f64) * 0.2;
        let hi = lo + 0.2;
        let bucket: Vec<f64> = scored
            .iter()
            .filter(|&&(c, _)| {
                if b == num_bins - 1 {
                    c >= lo && c <= hi + 1e-6
                } else {
                    c >= lo && c < hi
                }
            })
            .map(|&(_, q)| q)
            .collect();
        let mean_chrf = if bucket.is_empty() {
            0.0
        } else {
            bucket.iter().sum::<f64>() / bucket.len() as f64
        };
        histogram.push(ConfidenceHistogramBin {
            bin_start: lo,
            bin_end: hi,
            count: bucket.len(),
            mean_chrf,
        });
    }

    let n = scored.len();
    let mut curve = Vec::new();
    let coverages = [1.0_f64, 0.9, 0.8, 0.7, 0.6, 0.5, 0.3];
    for cov in coverages {
        if n == 0 {
            break;
        }
        let k = ((n as f64 * cov).ceil() as usize).clamp(1, n);
        let retained = &scored[..k];
        let min_conf = retained.last().map(|x| x.0).unwrap_or(0.0);
        let mean_chrf = retained.iter().map(|x| x.1).sum::<f64>() / k as f64;
        let selective_risk = (100.0 - mean_chrf).clamp(0.0, 100.0) / 100.0;
        curve.push(RiskCoveragePoint {
            coverage: (k as f64) / (n as f64),
            retained_count: k,
            min_confidence_threshold: min_conf,
            retained_mean_chrf: mean_chrf,
            selective_risk,
        });
    }

    let aurc = if curve.is_empty() {
        0.0
    } else {
        curve.iter().map(|p| p.selective_risk).sum::<f64>() / curve.len() as f64
    };

    SelectivePredictionSummary {
        total_examples: n,
        histogram,
        risk_coverage_curve: curve,
        area_under_risk_coverage: aurc,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::{LanguageId, RouteStatus};

    #[test]
    fn selective_abstention_lifts_retained_quality_when_confidence_is_calibrated() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let examples = vec![
            EvaluatedExample {
                id: "high".to_string(),
                source_lang: en.clone(),
                target_lang: fr.clone(),
                source_text: "NovaCore latency budget".to_string(),
                hypothesis_text: "NovaCore budget de latence".to_string(),
                reference_text: "NovaCore budget de latence".to_string(),
                status: RouteStatus::ValidatedDirect,
                confidence: 0.92,
                is_pivot: false,
                latency_ms: 8.0,
            },
            EvaluatedExample {
                id: "low".to_string(),
                source_lang: en,
                target_lang: fr,
                source_text: "NovaCore latency budget".to_string(),
                hypothesis_text: "Unrelated tokens".to_string(),
                reference_text: "NovaCore budget de latence".to_string(),
                status: RouteStatus::UnvalidatedPreview,
                confidence: 0.25,
                is_pivot: false,
                latency_ms: 8.0,
            },
        ];
        let rep = compute_risk_coverage_curve(&examples);
        let full = rep.risk_coverage_curve.first().unwrap();
        let half = rep.risk_coverage_curve.last().unwrap();
        assert!(half.retained_mean_chrf > full.retained_mean_chrf);
    }
}
