//! Multi-feature N-best hypothesis reranker integrating placeholder fidelity,
//! glossary term coverage, length-ratio prior, false-friend avoidance, and script purity.

use manytongues_spec::LanguageId;
use manytongues_unicode::audit_orthographic_compliance;
use serde::{Deserialize, Serialize};

use crate::calque_guard::detect_false_friends;
use crate::terminology_match::match_glossary_with_morphology;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RerankWeights {
    pub model_log_prob_weight: f64,
    pub placeholder_weight: f64,
    pub glossary_weight: f64,
    pub script_purity_weight: f64,
    pub length_ratio_weight: f64,
    pub false_friend_penalty: f64,
}

impl Default for RerankWeights {
    fn default() -> Self {
        Self {
            model_log_prob_weight: 0.45,
            placeholder_weight: 0.30,
            glossary_weight: 0.25,
            script_purity_weight: 0.15,
            length_ratio_weight: 0.10,
            false_friend_penalty: 0.35,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredHypothesisCandidate {
    pub index: usize,
    pub text: String,
    pub composite_score: f64,
    pub placeholder_fidelity: f64,
    pub glossary_hit_rate: f64,
    pub script_purity: f64,
    pub false_friend_count: usize,
}

/// Scores a single translation hypothesis candidate against source invariants and target constraints.
pub fn score_hypothesis_candidate(
    index: usize,
    source_text: &str,
    candidate_text: &str,
    model_score: f64,
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
    required_placeholders: &[String],
    expected_glossary_targets: &[String],
    weights: &RerankWeights,
) -> ScoredHypothesisCandidate {
    let ph_ok = if required_placeholders.is_empty() {
        1.0
    } else {
        let hits = required_placeholders
            .iter()
            .filter(|tok| candidate_text.contains(tok.as_str()))
            .count();
        hits as f64 / required_placeholders.len() as f64
    };

    let gl_ok = if expected_glossary_targets.is_empty() {
        1.0
    } else {
        let hits = expected_glossary_targets
            .iter()
            .filter(|term| {
                match_glossary_with_morphology(candidate_text, term, false)
                    .inflection_prefix_match
            })
            .count();
        hits as f64 / expected_glossary_targets.len() as f64
    };

    let ortho = audit_orthographic_compliance(candidate_text, tgt_lang);
    let purity = f64::from(ortho.script_purity);

    let len_ratio =
        candidate_text.chars().count().max(1) as f64 / source_text.chars().count().max(1) as f64;
    let len_score = (-(len_ratio - 1.08).powi(2) * 1.4).exp();

    let ff_alerts = detect_false_friends(src_lang, tgt_lang, source_text, candidate_text);
    let ff_count = ff_alerts.len();

    let composite = weights.model_log_prob_weight * model_score
        + weights.placeholder_weight * ph_ok
        + weights.glossary_weight * gl_ok
        + weights.script_purity_weight * purity
        + weights.length_ratio_weight * len_score
        - weights.false_friend_penalty * (ff_count as f64);

    ScoredHypothesisCandidate {
        index,
        text: candidate_text.to_string(),
        composite_score: composite,
        placeholder_fidelity: ph_ok,
        glossary_hit_rate: gl_ok,
        script_purity: purity,
        false_friend_count: ff_count,
    }
}

/// Reranks N-best candidates and returns the top-scoring candidate first.
pub fn rerank_nbest_candidates(
    source_text: &str,
    candidates: &[(String, f64)], // (candidate_text, normalized_model_score)
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
    required_placeholders: &[String],
    expected_glossary_targets: &[String],
    weights: &RerankWeights,
) -> Vec<ScoredHypothesisCandidate> {
    let mut scored: Vec<ScoredHypothesisCandidate> = candidates
        .iter()
        .enumerate()
        .map(|(i, (txt, sc))| {
            score_hypothesis_candidate(
                i,
                source_text,
                txt,
                *sc,
                src_lang,
                tgt_lang,
                required_placeholders,
                expected_glossary_targets,
                weights,
            )
        })
        .collect();

    scored.sort_by(|a, b| {
        b.composite_score
            .partial_cmp(&a.composite_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    scored
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_candidate_preserving_numbers_and_glossary_over_false_friend() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let es = LanguageId::parse("spa_Latn").unwrap();
        let cands = vec![
            ("Actualmente tiene 10 nodos".to_string(), -0.35),
            ("De hecho tiene 12 nodos".to_string(), -0.40),
        ];
        let ranked = rerank_nbest_candidates(
            "Actually it has 12 nodes",
            &cands,
            &en,
            &es,
            &["12".to_string()],
            &[],
            &RerankWeights::default(),
        );
        assert_eq!(ranked[0].index, 1);
        assert_eq!(ranked[0].placeholder_fidelity, 1.0);
    }
}
