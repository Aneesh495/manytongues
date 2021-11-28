//! Document-level context reranker rewarding carryover terminology consistency
//! and penalizing cross-sentence register or entity drift.

use serde::{Deserialize, Serialize};

use crate::carryover::CarryoverWindow;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextRerankResult {
    pub candidate_text: String,
    pub base_score: f32,
    pub context_bonus: f32,
    pub final_score: f32,
    pub locked_terms_matched: usize,
}

/// Reranks translation candidates against document carryover locked terminology and context.
pub fn rerank_with_document_context(
    source_text: &str,
    candidates: &[(String, f32)],
    carryover: &CarryoverWindow,
) -> Vec<ContextRerankResult> {
    let src_low = source_text.to_lowercase();
    let mut scored = Vec::with_capacity(candidates.len());

    for (cand, base_score) in candidates {
        let cand_low = cand.to_lowercase();
        let mut matched = 0usize;
        let mut missed = 0usize;

        for (src_term, locked_tgt) in &carryover.locked_terms {
            if src_low.contains(&src_term.to_lowercase()) {
                if cand_low.contains(&locked_tgt.to_lowercase()) {
                    matched += 1;
                } else {
                    missed += 1;
                }
            }
        }

        let bonus = (matched as f32) * 1.4 - (missed as f32) * 2.2;
        scored.push(ContextRerankResult {
            candidate_text: cand.clone(),
            base_score: *base_score,
            context_bonus: bonus,
            final_score: base_score + bonus,
            locked_terms_matched: matched,
        });
    }

    scored.sort_by(|a, b| {
        b.final_score
            .partial_cmp(&a.final_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    scored
}
