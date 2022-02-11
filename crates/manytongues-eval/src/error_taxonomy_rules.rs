//! Structured bilingual error taxonomy diagnostic rules mapping observed failure modes
//! to concrete engineering remediations across data, tokenizer, routing, and beam controls.

use serde::{Deserialize, Serialize};

use crate::taxonomy::ErrorMode;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorRemediationAdvice {
    pub error_mode: String,
    pub subsystem: String,
    pub root_cause: String,
    pub recommended_action: String,
    pub severity_weight: f64,
}

/// Maps every `ErrorMode` variant into its engineering diagnostic rule & fix path.
pub fn advice_for_error_mode(mode: ErrorMode) -> ErrorRemediationAdvice {
    match mode {
        ErrorMode::NumberMismatch => ErrorRemediationAdvice {
            error_mode: "NumberMismatch".to_string(),
            subsystem: "manytongues-unicode::placeholders / infer::beam".to_string(),
            root_cause: "Numeric or percentage span bypassed regex extraction or hallucinated a duplicate slot".to_string(),
            recommended_action: "Verify 1:1 placeholder mask in beam search and normalize Arabic/Devanagari digits prior to extraction".to_string(),
            severity_weight: 1.0,
        },
        ErrorMode::NamedEntityDrift => ErrorRemediationAdvice {
            error_mode: "NamedEntityDrift".to_string(),
            subsystem: "manytongues-routing::glossary_compiler".to_string(),
            root_cause: "Protected brand or technical identifier dropped from request protected_brands list".to_string(),
            recommended_action: "Register entity in persistent protectedBrands list or bind explicit GlossaryRule".to_string(),
            severity_weight: 0.90,
        },
        ErrorMode::CodeSwitchFailure => ErrorRemediationAdvice {
            error_mode: "CodeSwitchFailure".to_string(),
            subsystem: "manytongues-unicode::script / manytongues-corpus::synth_cs".to_string(),
            root_cause: "Foreign-script clause was rewritten instead of isolated via <cs_start>/<cs_end> markers".to_string(),
            recommended_action: "Increase code-switched synthetic mixing ratio and check script segmentation threshold".to_string(),
            severity_weight: 0.85,
        },
        ErrorMode::FalseFriend => ErrorRemediationAdvice {
            error_mode: "FalseFriend".to_string(),
            subsystem: "manytongues-routing::calque_guard".to_string(),
            root_cause: "Cognate surface similarity biased decoder toward misleading lexical transfer".to_string(),
            recommended_action: "Add explicit pair override to calque_guard and boost negative preference in rescorer".to_string(),
            severity_weight: 0.70,
        },
        ErrorMode::ContextualAgreement => ErrorRemediationAdvice {
            error_mode: "ContextualAgreement".to_string(),
            subsystem: "manytongues-routing::discourse_rules / carryover".to_string(),
            root_cause: "Target sentence drifted between formal V and informal T pronoun forms across segments".to_string(),
            recommended_action: "Condition segment with CarryoverWindow prefix and lock <style:formal>/<style:informal>".to_string(),
            severity_weight: 0.65,
        },
        ErrorMode::LongContextDrop => ErrorRemediationAdvice {
            error_mode: "LongContextDrop".to_string(),
            subsystem: "manytongues-infer::decoding_policy".to_string(),
            root_cause: "EOS emitted early on multi-clause sentence due to low length penalty".to_string(),
            recommended_action: "Raise length_penalty in DecodeHorizonPlan and suppress EOS during initial min_target_tokens".to_string(),
            severity_weight: 0.80,
        },
        ErrorMode::UnseenScriptFallback => ErrorRemediationAdvice {
            error_mode: "UnseenScriptFallback".to_string(),
            subsystem: "manytongues-routing::graph / spec::RouteStatus".to_string(),
            root_cause: "Requested target uses a script outside trained writing systems".to_string(),
            recommended_action: "Enforce confidence ceiling <= 0.45 / Unsupported = 0.0 and display transliteration preview".to_string(),
            severity_weight: 1.0,
        },
        ErrorMode::IdiomLiteralism | ErrorMode::LiteralVsNatural => {
            ErrorRemediationAdvice {
                error_mode: format!("{mode:?}"),
                subsystem: "manytongues-ml::train / curriculum".to_string(),
                root_cause: "Word-by-word calquing or stylistic drift under limited conversational training steps".to_string(),
                recommended_action: "Increase training horizon with higher conversational / Tatoeba temperature sampling".to_string(),
                severity_weight: 0.55,
            }
        }
    }
}

/// Generates ranked remediation recommendations from an observed list of `ErrorMode` counts.
pub fn recommend_remediations(counts: &[(ErrorMode, usize)]) -> Vec<ErrorRemediationAdvice> {
    let mut ranked: Vec<(f64, ErrorRemediationAdvice)> = counts
        .iter()
        .filter(|&&(_, n)| n > 0)
        .map(|&(mode, n)| {
            let adv = advice_for_error_mode(mode);
            let impact = (n as f64) * adv.severity_weight;
            (impact, adv)
        })
        .collect();
    ranked.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    ranked.into_iter().map(|(_, adv)| adv).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_high_severity_error_remediations_first() {
        let recs = recommend_remediations(&[
            (ErrorMode::LiteralVsNatural, 4),
            (ErrorMode::NumberMismatch, 3),
            (ErrorMode::UnseenScriptFallback, 1),
        ]);
        assert_eq!(recs.len(), 3);
        assert_eq!(recs[0].error_mode, "NumberMismatch");
    }
}
