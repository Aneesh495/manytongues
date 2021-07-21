//! Comparative Byte-Pair Encoding (BPE) trainer and tokenizer used to benchmark
//! subword segmentation independently of the neural translation model.

use std::collections::HashMap;

use manytongues_spec::ScriptCode;
use manytongues_unicode::normalize_for_script;
use serde::{Deserialize, Serialize};

use crate::specials::SPIECE_UNDERLINE;

/// Single BPE merge rule `(left, right) -> merged`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BpeMergeRule {
    pub left: String,
    pub right: String,
    pub merged: String,
}

/// Standalone BPE tokenizer model.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BpeModel {
    pub merges: Vec<BpeMergeRule>,
    pub vocab: HashMap<String, u32>,
}

impl BpeModel {
    /// Trains deterministic BPE merge operations up to `max_merges`.
    pub fn train(sentences: &[(String, ScriptCode)], max_merges: usize) -> Self {
        let mut word_freqs: HashMap<Vec<String>, usize> = HashMap::new();
        for (raw, script) in sentences {
            let norm = normalize_for_script(raw, *script);
            for w in norm.split_whitespace() {
                let mut syms: Vec<String> = Vec::with_capacity(w.len() + 1);
                syms.push(SPIECE_UNDERLINE.to_string());
                for ch in w.chars() {
                    syms.push(ch.to_string());
                }
                *word_freqs.entry(syms).or_insert(0) += 1;
            }
        }

        let mut merges = Vec::with_capacity(max_merges);
        for _ in 0..max_merges {
            let mut pair_counts: HashMap<(String, String), usize> = HashMap::new();
            for (syms, &freq) in &word_freqs {
                for win in syms.windows(2) {
                    *pair_counts
                        .entry((win[0].clone(), win[1].clone()))
                        .or_insert(0) += freq;
                }
            }
            let Some(((left, right), count)) = pair_counts
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
            else {
                break;
            };
            if count < 2 {
                break;
            }
            let merged = format!("{left}{right}");
            let mut updated: HashMap<Vec<String>, usize> = HashMap::with_capacity(word_freqs.len());
            for (syms, freq) in word_freqs {
                let mut next_syms = Vec::with_capacity(syms.len());
                let mut i = 0;
                while i < syms.len() {
                    if i + 1 < syms.len() && syms[i] == left && syms[i + 1] == right {
                        next_syms.push(merged.clone());
                        i += 2;
                    } else {
                        next_syms.push(syms[i].clone());
                        i += 1;
                    }
                }
                *updated.entry(next_syms).or_insert(0) += freq;
            }
            word_freqs = updated;
            merges.push(BpeMergeRule {
                left,
                right,
                merged,
            });
        }

        let mut vocab = HashMap::new();
        let mut next_id = 0u32;
        for syms in word_freqs.keys() {
            for s in syms {
                if !vocab.contains_key(s) {
                    vocab.insert(s.clone(), next_id);
                    next_id += 1;
                }
            }
        }
        Self { merges, vocab }
    }

    /// Segments text into BPE subword strings.
    pub fn segment(&self, text: &str, script: ScriptCode) -> Vec<String> {
        let norm = normalize_for_script(text, script);
        let merge_ranks: HashMap<(&str, &str), usize> = self
            .merges
            .iter()
            .enumerate()
            .map(|(i, m)| ((m.left.as_str(), m.right.as_str()), i))
            .collect();

        let mut pieces = Vec::new();
        for w in norm.split_whitespace() {
            let mut syms: Vec<String> = Vec::with_capacity(w.len() + 1);
            syms.push(SPIECE_UNDERLINE.to_string());
            for ch in w.chars() {
                syms.push(ch.to_string());
            }
            loop {
                let mut best: Option<(usize, usize)> = None;
                for i in 0..syms.len().saturating_sub(1) {
                    if let Some(&rank) = merge_ranks.get(&(syms[i].as_str(), syms[i + 1].as_str()))
                        && best.map(|(_, br)| rank < br).unwrap_or(true)
                    {
                        best = Some((i, rank));
                    }
                }
                let Some((idx, _)) = best else {
                    break;
                };
                let merged = format!("{}{}", syms[idx], syms[idx + 1]);
                syms[idx] = merged;
                syms.remove(idx + 1);
            }
            pieces.extend(syms);
        }
        pieces
    }
}
