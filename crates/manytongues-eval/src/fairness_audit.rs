//! Cross-script & multi-language fairness / parity evaluator measuring disparity
//! (max-min gap and Gini coefficient) across Latn, Cyrl, Arab, Deva, and Grek targets.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::metrics::compute_chrf_pp;
use crate::verifier::EvaluatedExample;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptParitySummary {
    pub script: String,
    pub sample_count: usize,
    pub mean_chrf: f64,
    pub mean_confidence: f64,
    pub abstention_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossScriptFairnessReport {
    pub scripts: Vec<ScriptParitySummary>,
    pub chrf_max_min_gap: f64,
    pub chrf_gini_coefficient: f64,
    pub latency_ratio_max_min: f64,
}

/// Evaluates cross-script parity and Gini dispersion across target writing systems.
pub fn audit_cross_script_fairness(examples: &[EvaluatedExample]) -> CrossScriptFairnessReport {
    let mut by_script: BTreeMap<String, Vec<&EvaluatedExample>> = BTreeMap::new();
    for ex in examples {
        by_script
            .entry(format!("{:?}", ex.target_lang.script()))
            .or_default()
            .push(ex);
    }

    let mut scripts = Vec::with_capacity(by_script.len());
    let mut latencies = Vec::new();
    let mut chrf_vals = Vec::new();

    for (script, items) in by_script {
        let hyp_ref: Vec<(String, String)> = items
            .iter()
            .map(|e| (e.hypothesis_text.clone(), e.reference_text.clone()))
            .collect();
        let mean_chrf = compute_chrf_pp(&hyp_ref);
        let n = items.len().max(1) as f64;
        let mean_confidence = items.iter().map(|e| f64::from(e.confidence)).sum::<f64>() / n;
        let mean_lat = items.iter().map(|e| e.latency_ms).sum::<f64>() / n;
        let abstained = items.iter().filter(|e| !e.status.is_validated()).count() as f64 / n;

        chrf_vals.push(mean_chrf);
        latencies.push(mean_lat);
        scripts.push(ScriptParitySummary {
            script,
            sample_count: items.len(),
            mean_chrf,
            mean_confidence,
            abstention_rate: abstained,
        });
    }

    let min_chrf = chrf_vals.iter().copied().fold(f64::INFINITY, f64::min);
    let max_chrf = chrf_vals.iter().copied().fold(0.0_f64, f64::max);
    let chrf_max_min_gap = if min_chrf.is_finite() {
        (max_chrf - min_chrf).max(0.0)
    } else {
        0.0
    };

    let min_lat = latencies.iter().copied().fold(f64::INFINITY, f64::min);
    let max_lat = latencies.iter().copied().fold(0.0_f64, f64::max);
    let latency_ratio_max_min = if min_lat.is_finite() && min_lat > 1e-3 {
        max_lat / min_lat
    } else {
        1.0
    };

    CrossScriptFairnessReport {
        scripts,
        chrf_max_min_gap,
        chrf_gini_coefficient: compute_gini(&chrf_vals),
        latency_ratio_max_min,
    }
}

fn compute_gini(values: &[f64]) -> f64 {
    let n = values.len();
    if n <= 1 {
        return 0.0;
    }
    let total: f64 = values.iter().sum();
    if total <= 0.0 {
        return 0.0;
    }
    let mut abs_diff_sum = 0.0;
    for a in values {
        for b in values {
            abs_diff_sum += (a - b).abs();
        }
    }
    abs_diff_sum / (2.0 * (n as f64) * total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::{LanguageId, RouteStatus};

    #[test]
    fn computes_cross_script_gap_and_gini() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let ru = LanguageId::parse("rus_Cyrl").unwrap();

        let examples = vec![
            EvaluatedExample {
                id: "1".to_string(),
                source_lang: en.clone(),
                target_lang: fr,
                source_text: "Hello world 10".to_string(),
                hypothesis_text: "Bonjour monde 10".to_string(),
                reference_text: "Bonjour monde 10".to_string(),
                status: RouteStatus::ValidatedDirect,
                confidence: 0.90,
                is_pivot: false,
                latency_ms: 8.0,
            },
            EvaluatedExample {
                id: "2".to_string(),
                source_lang: en,
                target_lang: ru,
                source_text: "Hello world 10".to_string(),
                hypothesis_text: "Привет 10".to_string(),
                reference_text: "Привет мир 10".to_string(),
                status: RouteStatus::ValidatedDirect,
                confidence: 0.78,
                is_pivot: false,
                latency_ms: 12.0,
            },
        ];
        let rep = audit_cross_script_fairness(&examples);
        assert_eq!(rep.scripts.len(), 2);
        assert!(rep.chrf_gini_coefficient >= 0.0 && rep.chrf_gini_coefficient <= 1.0);
        assert!(rep.latency_ratio_max_min >= 1.0);
    }
}
