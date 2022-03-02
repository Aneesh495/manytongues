//! Multi-slot finite-state constraint tracker enforcing 1:1 placeholder token parity
//! and multi-token glossary term completion during beam search decoding.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhraseConstraint {
    pub label: String,
    pub piece_ids: Vec<u32>,
}

/// Finite-state hypothesis state tracking remaining placeholder tokens & multi-token glossary sequences.
#[derive(Debug, Clone)]
pub struct MultiSlotConstraintTracker {
    expected_placeholders: HashSet<u32>,
    emitted_placeholders: HashSet<u32>,
    phrase_constraints: Vec<PhraseConstraint>,
    phrase_progress: Vec<usize>,
    completed_phrases: usize,
}

impl MultiSlotConstraintTracker {
    pub fn new(placeholder_piece_ids: &[u32], phrase_constraints: Vec<PhraseConstraint>) -> Self {
        let n = phrase_constraints.len();
        Self {
            expected_placeholders: placeholder_piece_ids.iter().copied().collect(),
            emitted_placeholders: HashSet::new(),
            phrase_constraints,
            phrase_progress: vec![0; n],
            completed_phrases: 0,
        }
    }

    /// Returns a logit bonus/penalty adjustment for proposing candidate `token_id`.
    pub fn candidate_logit_bias(&self, token_id: u32, eos_id: u32) -> f32 {
        if token_id == eos_id {
            let missing = self
                .expected_placeholders
                .difference(&self.emitted_placeholders)
                .count();
            if missing > 0 {
                return -18.0; // Discourage EOS while placeholders remain un-emitted
            }
            return 0.0;
        }
        if self.expected_placeholders.contains(&token_id) {
            return if self.emitted_placeholders.contains(&token_id) {
                -25.0 // Suppress duplicate placeholder emissions
            } else {
                3.5
            };
        }
        for (idx, p) in self.phrase_constraints.iter().enumerate() {
            let cur = self.phrase_progress[idx];
            if cur < p.piece_ids.len() && p.piece_ids[cur] == token_id {
                return 2.2;
            }
        }
        0.0
    }

    /// Advances finite-state counters when `token_id` is committed onto a beam hypothesis.
    pub fn advance(&mut self, token_id: u32) {
        if self.expected_placeholders.contains(&token_id) {
            self.emitted_placeholders.insert(token_id);
        }
        for (idx, p) in self.phrase_constraints.iter().enumerate() {
            let cur = self.phrase_progress[idx];
            if cur < p.piece_ids.len() {
                if p.piece_ids[cur] == token_id {
                    self.phrase_progress[idx] += 1;
                    if self.phrase_progress[idx] == p.piece_ids.len() {
                        self.completed_phrases += 1;
                    }
                } else if p.piece_ids.first().copied() == Some(token_id) {
                    self.phrase_progress[idx] = 1;
                } else {
                    self.phrase_progress[idx] = 0;
                }
            }
        }
    }

    pub fn missing_placeholder_count(&self) -> usize {
        self.expected_placeholders
            .difference(&self.emitted_placeholders)
            .count()
    }

    pub fn completed_phrase_count(&self) -> usize {
        self.completed_phrases
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_placeholder_parity_and_completes_multi_token_glossary_phrase() {
        let eos = 3u32;
        let mut tracker = MultiSlotConstraintTracker::new(
            &[101, 102],
            vec![PhraseConstraint {
                label: "budget de latence".to_string(),
                piece_ids: vec![50, 51, 52],
            }],
        );
        assert!(tracker.candidate_logit_bias(eos, eos) < -10.0);
        assert!(tracker.candidate_logit_bias(101, eos) > 0.0);

        tracker.advance(101);
        assert!(tracker.candidate_logit_bias(101, eos) < -10.0); // duplicate blocked
        tracker.advance(50);
        tracker.advance(51);
        tracker.advance(52);
        assert_eq!(tracker.completed_phrase_count(), 1);
        tracker.advance(102);
        assert_eq!(tracker.missing_placeholder_count(), 0);
        assert_eq!(tracker.candidate_logit_bias(eos, eos), 0.0);
    }
}
