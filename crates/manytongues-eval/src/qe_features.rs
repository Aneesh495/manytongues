//! Reference-free Quality Estimation feature extractor combining length fertility,
//! script purity, numeric preservation, decoder margins, and route hop penalties.

use manytongues_spec::{LanguageId, RouteStatus};
use manytongues_unicode::profile_scripts;
use serde::{Deserialize, Serialize};

use crate::metrics::compute_numeric_preservation;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QeFeatureVector {
    pub length_ratio_deviation: f64,
    pub target_script_purity: f64,
    pub numeric_preservation: f64,
    pub decoder_margin: f64,
    pub attention_coverage: f64,
    pub is_pivot_flag: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QeFeatureWeights {
    pub bias: f64,
    pub length_ratio_dev_w: f64,
    pub script_purity_w: f64,
    pub numeric_w: f64,
    pub margin_w: f64,
    pub coverage_w: f64,
    pub pivot_w: f64,
}

impl Default for QeFeatureWeights {
    fn default() -> Self {
        Self {
            bias: -0.6,
            length_ratio_dev_w: -1.1,
            script_purity_w: 1.4,
            numeric_w: 1.2,
            margin_w: 1.8,
            coverage_w: 0.9,
            pivot_w: -0.45,
        }
    }
}

/// Extracts reference-free QE features for a single translated segment.
pub fn extract_qe_features(
    source_text: &str,
    hypothesis_text: &str,
    target_lang: &LanguageId,
    decoder_margin: f64,
    attention_coverage: f64,
    is_pivot: bool,
) -> QeFeatureVector {
    let s_chars = source_text.chars().count().max(1) as f64;
    let h_chars = hypothesis_text.chars().count().max(1) as f64;
    let ratio_dev = ((h_chars / s_chars) - 1.0).abs().min(3.0);

    let prof = profile_scripts(hypothesis_text);
    let tgt_sc = target_lang.script();
    let script_purity = if prof.total_letters == 0 {
        0.5
    } else {
        prof.counts.get(&tgt_sc).copied().unwrap_or(0) as f64 / prof.total_letters as f64
    };

    let num_pres = compute_numeric_preservation(&[(
        source_text.to_string(),
        hypothesis_text.to_string(),
    )]);

    QeFeatureVector {
        length_ratio_deviation: ratio_dev,
        target_script_purity: script_purity,
        numeric_preservation: num_pres,
        decoder_margin: decoder_margin.clamp(0.0, 1.0),
        attention_coverage: attention_coverage.clamp(0.0, 1.0),
        is_pivot_flag: if is_pivot { 1.0 } else { 0.0 },
    }
}

/// Scores a `QeFeatureVector` through logistic regression capped by `RouteStatus::confidence_ceiling`.
pub fn score_qe_features(
    f: &QeFeatureVector,
    w: &QeFeatureWeights,
    status: RouteStatus,
) -> f32 {
    let z = w.bias
        + w.length_ratio_dev_w * f.length_ratio_deviation
        + w.script_purity_w * f.target_script_purity
        + w.numeric_w * f.numeric_preservation
        + w.margin_w * f.decoder_margin
        + w.coverage_w * f.attention_coverage
        + w.pivot_w * f.is_pivot_flag;
    let p = (1.0 / (1.0 + (-z.clamp(-20.0, 20.0)).exp())) as f32;
    p.min(status.confidence_ceiling())
}
