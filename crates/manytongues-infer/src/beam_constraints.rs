//! Finite-state multi-token glossary constraint tracker for forced-phrase beam decoding.

use std::collections::HashSet;

use manytongues_vocab::UnigramVocab;

/// Tracks multi-token glossary phrase progress across beam hypotheses.
#[derive(Debug, Clone)]
pub struct GlossaryConstraintFsa {
    pub phrases: Vec<Vec<u32>>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FsaBeamState {
    /// For each phrase index, how many prefix tokens have been matched consecutively (or `usize::MAX` if completed).
    pub progress: Vec<usize>,
}

impl GlossaryConstraintFsa {
    /// Encodes target glossary terms into token-ID sequences for constrained decoding.
    pub fn from_target_terms(terms: &[String], vocab: &UnigramVocab, script: manytongues_spec::ScriptCode) -> Self {
        let phrases = terms
            .iter()
            .map(|t| vocab.encode(t, script))
            .filter(|ids| !ids.is_empty())
            .collect();
        Self { phrases }
    }

    pub fn initial_state(&self) -> FsaBeamState {
        FsaBeamState {
            progress: vec![0; self.phrases.len()],
        }
    }

    /// Advances FSA progress when `token_id` is emitted.
    pub fn advance(&self, state: &FsaBeamState, token_id: u32) -> FsaBeamState {
        let mut next = state.progress.clone();
        for (i, phrase) in self.phrases.iter().enumerate() {
            if next[i] == usize::MAX {
                continue;
            }
            if phrase.get(next[i]).copied() == Some(token_id) {
                next[i] += 1;
                if next[i] >= phrase.len() {
                    next[i] = usize::MAX;
                }
            } else if phrase.first().copied() == Some(token_id) {
                next[i] = if phrase.len() == 1 { usize::MAX } else { 1 };
            } else {
                next[i] = 0;
            }
        }
        FsaBeamState { progress: next }
    }

    /// Returns set of next expected token IDs for unfinished glossary phrases.
    pub fn expected_next_tokens(&self, state: &FsaBeamState) -> HashSet<u32> {
        let mut out = HashSet::new();
        for (i, phrase) in self.phrases.iter().enumerate() {
            let p = state.progress[i];
            if p != usize::MAX
                && let Some(&tid) = phrase.get(p)
            {
                out.insert(tid);
            }
        }
        out
    }

    /// Returns true when all multi-token glossary phrases have been emitted at least once.
    pub fn all_satisfied(&self, state: &FsaBeamState) -> bool {
        state.progress.iter().all(|&p| p == usize::MAX)
    }
}
