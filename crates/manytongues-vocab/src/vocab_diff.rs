//! Vocabulary comparison tool diffing two `.mtvoc` Unigram models across piece
//! survival, control-token compatibility, and piece length statistics.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::unigram::UnigramVocab;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VocabDiffReport {
    pub vocab_a_size: usize,
    pub vocab_b_size: usize,
    pub shared_pieces: usize,
    pub jaccard_similarity: f64,
    pub controls_identical: bool,
    pub only_in_a_count: usize,
    pub only_in_b_count: usize,
    pub sample_added_pieces: Vec<String>,
    pub sample_removed_pieces: Vec<String>,
}

/// Diffs two `UnigramVocab` instances to verify control token alignment and measure overlap.
pub fn diff_vocabs(a: &UnigramVocab, b: &UnigramVocab) -> VocabDiffReport {
    let set_a: HashSet<&str> = a
        .pieces
        .iter()
        .filter(|p| !p.is_control)
        .map(|p| p.piece.as_str())
        .collect();
    let set_b: HashSet<&str> = b
        .pieces
        .iter()
        .filter(|p| !p.is_control)
        .map(|p| p.piece.as_str())
        .collect();

    let shared_pieces = set_a.intersection(&set_b).count();
    let union_n = set_a.union(&set_b).count();

    let mut only_a: Vec<String> = set_a.difference(&set_b).map(|s| (*s).to_string()).collect();
    let mut only_b: Vec<String> = set_b.difference(&set_a).map(|s| (*s).to_string()).collect();
    only_a.sort();
    only_b.sort();

    let ctrl_a: Vec<&str> = a
        .pieces
        .iter()
        .filter(|p| p.is_control)
        .map(|p| p.piece.as_str())
        .collect();
    let ctrl_b: Vec<&str> = b
        .pieces
        .iter()
        .filter(|p| p.is_control)
        .map(|p| p.piece.as_str())
        .collect();
    let controls_identical = ctrl_a == ctrl_b && a.special_ids.eos_id == b.special_ids.eos_id;

    VocabDiffReport {
        vocab_a_size: a.vocab_size,
        vocab_b_size: b.vocab_size,
        shared_pieces,
        jaccard_similarity: shared_pieces as f64 / union_n.max(1) as f64,
        controls_identical,
        only_in_a_count: only_a.len(),
        only_in_b_count: only_b.len(),
        sample_added_pieces: only_b.into_iter().take(12).collect(),
        sample_removed_pieces: only_a.into_iter().take(12).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unigram::TrainerConfig;
    use manytongues_spec::{LanguageRegistry, ScriptCode};

    #[test]
    fn diffs_two_trained_vocabs_preserving_control_tokens() {
        let reg = LanguageRegistry::launch_default();
        let c1 = vec![("NovaCore latency partitions shards".to_string(), ScriptCode::Latn)];
        let c2 = vec![("NovaCore latency throughput clusters".to_string(), ScriptCode::Latn)];
        let v1 = UnigramVocab::train_from_sentences(
            &c1,
            &reg,
            &TrainerConfig {
                vocab_size: 512,
                min_piece_count: 1,
                ..Default::default()
            },
        )
        .unwrap();
        let v2 = UnigramVocab::train_from_sentences(
            &c2,
            &reg,
            &TrainerConfig {
                vocab_size: 512,
                min_piece_count: 1,
                ..Default::default()
            },
        )
        .unwrap();

        let rep = diff_vocabs(&v1, &v2);
        assert!(rep.controls_identical);
        assert!(rep.shared_pieces > 0);
    }
}
