//! Multi-signal beam candidate rescorer combining model log-probability,
//! placeholder preservation, glossary adherence, and length-ratio regularity.

use manytongues_spec::GlossaryRule;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RescoreWeights {
    pub log_prob_weight: f32,
    pub placeholder_bonus: f32,
    pub glossary_bonus: f32,
    pub length_ratio_penalty: f32,
}

impl Default for RescoreWeights {
    fn default() -> Self {
        Self {
            log_prob_weight: 1.0,
            placeholder_bonus: 3.5,
            glossary_bonus: 2.5,
            length_ratio_penalty: 1.2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredCandidate {
    pub text: String,
    pub model_score: f32,
    pub combined_score: f32,
    pub missing_placeholders: usize,
    pub matched_glossary: usize,
}

/// Rescores multiple candidate translations against structural invariants.
pub fn rescore_candidates(
    source_text: &str,
    candidates: &[(String, f32)],
    required_tokens: &[String],
    glossary: &[GlossaryRule],
    weights: &RescoreWeights,
) -> Vec<ScoredCandidate> {
    let src_len = source_text.split_whitespace().count().max(1) as f32;
    let mut out = Vec::with_capacity(candidates.len());

    for (text, model_score) in candidates {
        let missing_ph = required_tokens
            .iter()
            .filter(|tok| !text.contains(tok.as_str()))
            .count();
        let matched_gloss = glossary
            .iter()
            .filter(|g| text.to_lowercase().contains(&g.target_term.to_lowercase()))
            .count();

        let tgt_len = text.split_whitespace().count().max(1) as f32;
        let len_dev = (tgt_len / src_len - 1.0).abs();

        let combined = weights.log_prob_weight * model_score
            - weights.placeholder_bonus * (missing_ph as f32)
            + weights.glossary_bonus * (matched_gloss as f32)
            - weights.length_ratio_penalty * len_dev;

        out.push(ScoredCandidate {
            text: text.clone(),
            model_score: *model_score,
            combined_score: combined,
            missing_placeholders: missing_ph,
            matched_glossary: matched_gloss,
        });
    }

    out.sort_by(|a, b| {
        b.combined_score
            .partial_cmp(&a.combined_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}
