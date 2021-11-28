//! Composite multi-signal translation quality metric explicitly labeled as an
//! internal reference-aware heuristic (no external pretrained model dependency).

use std::collections::HashSet;

use manytongues_spec::LanguageId;
use manytongues_unicode::morphology::analyze_word_morphology;
use serde::{Deserialize, Serialize};

use crate::metrics::{compute_chrf_pp, compute_numeric_preservation};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompositeScoreBreakdown {
    pub scorer_label: String,
    pub chrf_pp: f64,
    pub morph_stem_f1: f64,
    pub numeric_preservation: f64,
    pub length_penalty: f64,
    pub composite_score: f64,
}

/// Computes an internal reference-aware composite quality score combining chrF++,
/// morphological stem overlap, numeric preservation, and length ratio regularity.
pub fn compute_composite_mt_score(
    source: &str,
    hypothesis: &str,
    reference: &str,
    target_lang: &LanguageId,
) -> CompositeScoreBreakdown {
    let chrf = compute_chrf_pp(&[(hypothesis.to_string(), reference.to_string())]);
    let num_pres = compute_numeric_preservation(&[(source.to_string(), hypothesis.to_string())]);

    let h_stems: HashSet<String> = hypothesis
        .split_whitespace()
        .map(|w| analyze_word_morphology(w, target_lang).stem)
        .filter(|s| !s.is_empty())
        .collect();
    let r_stems: HashSet<String> = reference
        .split_whitespace()
        .map(|w| analyze_word_morphology(w, target_lang).stem)
        .filter(|s| !s.is_empty())
        .collect();

    let inter = h_stems.intersection(&r_stems).count() as f64;
    let stem_p = inter / h_stems.len().max(1) as f64;
    let stem_r = inter / r_stems.len().max(1) as f64;
    let morph_f1 = if stem_p + stem_r > 0.0 {
        100.0 * (2.0 * stem_p * stem_r) / (stem_p + stem_r)
    } else {
        0.0
    };

    let h_len = hypothesis.chars().count().max(1) as f64;
    let r_len = reference.chars().count().max(1) as f64;
    let diff = (h_len - r_len) / r_len;
    let length_penalty = (-0.5 * diff * diff * 4.0).exp();

    let composite = (0.55 * chrf + 0.30 * morph_f1 + 15.0 * num_pres) * length_penalty;

    CompositeScoreBreakdown {
        scorer_label: "manytongues_internal_composite_v1".to_string(),
        chrf_pp: chrf,
        morph_stem_f1: morph_f1,
        numeric_preservation: num_pres,
        length_penalty,
        composite_score: composite.clamp(0.0, 100.0),
    }
}
