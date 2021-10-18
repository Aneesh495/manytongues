//! Prefix-trie index accelerating subword lookup during Viterbi encoding and lattice scoring.

use std::collections::BTreeMap;

use crate::unigram::UnigramVocab;

#[derive(Debug, Clone, Default)]
struct TrieNode {
    children: BTreeMap<u8, usize>,
    token_id: Option<u32>,
    log_prob: f64,
}

/// Byte-indexed prefix trie over non-control Unigram subword pieces.
#[derive(Debug, Clone)]
pub struct SubwordTrie {
    nodes: Vec<TrieNode>,
}

impl SubwordTrie {
    /// Builds a prefix trie from an existing `UnigramVocab`.
    pub fn from_vocab(vocab: &UnigramVocab) -> Self {
        let mut nodes = vec![TrieNode::default()];
        for (idx, piece) in vocab.pieces.iter().enumerate() {
            if piece.is_control {
                continue;
            }
            let mut cur = 0usize;
            for &b in piece.piece.as_bytes() {
                let next_idx = if let Some(&child) = nodes[cur].children.get(&b) {
                    child
                } else {
                    let ni = nodes.len();
                    nodes.push(TrieNode::default());
                    nodes[cur].children.insert(b, ni);
                    ni
                };
                cur = next_idx;
            }
            nodes[cur].token_id = Some(idx as u32);
            nodes[cur].log_prob = piece.log_prob;
        }
        Self { nodes }
    }

    /// Returns all valid `(end_byte_offset, token_id, log_prob)` matches starting at `start`.
    pub fn find_prefixes(&self, word_bytes: &[u8], start: usize) -> Vec<(usize, u32, f64)> {
        let mut matches = Vec::new();
        let mut cur = 0usize;
        for (offset, &b) in word_bytes[start..].iter().enumerate() {
            let Some(&next) = self.nodes[cur].children.get(&b) else {
                break;
            };
            cur = next;
            if let Some(tid) = self.nodes[cur].token_id {
                matches.push((start + offset + 1, tid, self.nodes[cur].log_prob));
            }
        }
        matches
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}
