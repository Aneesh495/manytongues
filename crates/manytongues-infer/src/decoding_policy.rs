//! Script- and fertility-aware autoregressive decode horizon & length-ratio guardrails
//! preventing early truncation or runaway repetition during CPU beam search.

use manytongues_spec::{LanguageId, ScriptCode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecodeHorizonPlan {
    pub source_tokens: usize,
    pub min_target_tokens: usize,
    pub max_target_tokens: usize,
    pub length_penalty: f32,
    pub repetition_penalty: f32,
    pub eos_suppress_steps: usize,
}

/// Estimates target subword length bounds from source length and cross-script fertility ratios.
pub fn compute_decode_horizon(
    src_tokens: usize,
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
    hard_cap_steps: usize,
) -> DecodeHorizonPlan {
    let src_s = src_lang.script();
    let tgt_s = tgt_lang.script();

    // Non-Latin agglutinative or abjad/abugida scripts often expand subword count relative to English/Romance
    let expansion = match (src_s, tgt_s) {
        (ScriptCode::Latn, ScriptCode::Arab | ScriptCode::Deva | ScriptCode::Grek) => 1.55,
        (ScriptCode::Arab | ScriptCode::Deva | ScriptCode::Grek, ScriptCode::Latn) => 1.15,
        _ => 1.35,
    };

    let min_tok = ((src_tokens as f64 * 0.35).floor() as usize).clamp(1, 24);
    let est_max = ((src_tokens as f64 * expansion + 18.0).ceil() as usize).clamp(24, hard_cap_steps.max(32));

    let length_penalty = match tgt_s {
        ScriptCode::Deva | ScriptCode::Arab => 0.85,
        ScriptCode::Cyrl | ScriptCode::Grek => 0.80,
        _ => 0.72,
    };

    DecodeHorizonPlan {
        source_tokens: src_tokens,
        min_target_tokens: min_tok,
        max_target_tokens: est_max,
        length_penalty,
        repetition_penalty: 1.18,
        eos_suppress_steps: min_tok.min(4),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_target_horizon_for_cross_script_expansion() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let hi = LanguageId::parse("hin_Deva").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();

        let p_hi = compute_decode_horizon(20, &en, &hi, 192);
        let p_fr = compute_decode_horizon(20, &en, &fr, 192);
        assert!(p_hi.max_target_tokens >= p_fr.max_target_tokens);
        assert!(p_hi.min_target_tokens >= 1);
    }
}
