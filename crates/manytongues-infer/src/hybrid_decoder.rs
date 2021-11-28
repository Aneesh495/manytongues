//! Hybrid decoder selector reconciling neural Transformer beam outputs
//! with fuzzy Translation Memory matches and glossary phrase constraints.

use serde::{Deserialize, Serialize};

use crate::retrieval::RetrievalMatch;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridDecodePolicy {
    pub tm_override_threshold: f32,
    pub tm_assist_threshold: f32,
    pub prefer_neural_when_trained: bool,
}

impl Default for HybridDecodePolicy {
    fn default() -> Self {
        Self {
            tm_override_threshold: 0.88,
            tm_assist_threshold: 0.65,
            prefer_neural_when_trained: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HybridSelection {
    pub chosen_text: String,
    pub source_kind: String,
    pub blended_confidence: f32,
}

/// Selects or blends neural beam output with fuzzy TM evidence according to `HybridDecodePolicy`.
pub fn select_hybrid_hypothesis(
    neural_text: &str,
    neural_conf: f32,
    trained_steps: usize,
    tm_match: Option<&RetrievalMatch>,
    policy: &HybridDecodePolicy,
) -> HybridSelection {
    if let Some(tm) = tm_match {
        if tm.similarity >= policy.tm_override_threshold {
            return HybridSelection {
                chosen_text: tm.target_text.clone(),
                source_kind: "tm_exact_override".to_string(),
                blended_confidence: (0.5 * neural_conf + 0.5 * tm.similarity).clamp(0.1, 0.96),
            };
        }
        if (trained_steps == 0 || !policy.prefer_neural_when_trained)
            && tm.similarity >= policy.tm_assist_threshold
        {
            return HybridSelection {
                chosen_text: tm.target_text.clone(),
                source_kind: "tm_fuzzy_assist".to_string(),
                blended_confidence: (0.4 * neural_conf + 0.6 * tm.similarity).clamp(0.1, 0.90),
            };
        }
    }

    HybridSelection {
        chosen_text: neural_text.to_string(),
        source_kind: if trained_steps > 0 {
            "neural_transformer".to_string()
        } else {
            "neural_untrained_preview".to_string()
        },
        blended_confidence: neural_conf,
    }
}
