//! Byte-Level BPE trainer and lossless encoder/decoder capable of representing
//! arbitrary Unicode code points across launch and unseen writing systems.

use std::collections::{BTreeMap, HashMap};

use manytongues_spec::ScriptCode;
use manytongues_unicode::normalize_for_script;
use serde::{Deserialize, Serialize};

use crate::specials::SPIECE_UNDERLINE;

/// Ranked merge rule in a Byte-Level BPE tokenizer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ByteBpeMerge {
    pub rank: usize,
    pub left: u32,
    pub right: u32,
    pub merged: u32,
}

/// Lossless Byte-Level BPE vocabulary supporting all UTF-8 byte sequences (0x00..=0xFF)
/// plus whitespace-prefixed merged byte sequences up to `vocab_size`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ByteLevelBpeModel {
    pub schema_version: String,
    pub vocab_size: usize,
    /// Mapping from piece ID -> raw bytes represented by that piece.
    pub id_to_bytes: Vec<Vec<u8>>,
    /// Ordered merges learned over normalized word byte sequences.
    pub merges: Vec<ByteBpeMerge>,
    /// Lookup from `(left, right)` -> `(merged_id, rank)` for fast greedy merging.
    #[serde(skip)]
    pair_ranks: HashMap<(u32, u32), (u32, usize)>,
}

impl ByteLevelBpeModel {
    /// Trains a lossless Byte-Level BPE vocabulary up to `target_vocab_size` (must be >= 256).
    pub fn train(sentences: &[(String, ScriptCode)], target_vocab_size: usize) -> Self {
        let cap = target_vocab_size.max(256);
        let mut id_to_bytes: Vec<Vec<u8>> = (0..=255u8).map(|b| vec![b]).collect();

        // Count unique space-prefixed UTF-8 words as u32 byte symbol vectors
        let mut word_counts: HashMap<Vec<u32>, usize> = HashMap::new();
        for (raw, script) in sentences {
            let norm = normalize_for_script(raw, *script);
            for w in norm.split_whitespace() {
                let prefixed = format!("{SPIECE_UNDERLINE}{w}");
                let syms: Vec<u32> = prefixed.as_bytes().iter().map(|&b| u32::from(b)).collect();
                *word_counts.entry(syms).or_insert(0) += 1;
            }
        }

        let mut merges = Vec::new();
        let max_merges = cap.saturating_sub(256);

        for rank in 0..max_merges {
            let mut pair_freq: HashMap<(u32, u32), usize> = HashMap::new();
            for (syms, &freq) in &word_counts {
                if syms.len() < 2 {
                    continue;
                }
                for win in syms.windows(2) {
                    *pair_freq.entry((win[0], win[1])).or_insert(0) += freq;
                }
            }
            let Some(((left, right), count)) = pair_freq
                .into_iter()
                .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
            else {
                break;
            };
            if count < 2 {
                break;
            }

            let merged_id = id_to_bytes.len() as u32;
            let mut merged_bytes = id_to_bytes[left as usize].clone();
            merged_bytes.extend_from_slice(&id_to_bytes[right as usize]);
            id_to_bytes.push(merged_bytes);

            let mut updated: HashMap<Vec<u32>, usize> = HashMap::with_capacity(word_counts.len());
            for (syms, freq) in word_counts {
                let mut next = Vec::with_capacity(syms.len());
                let mut i = 0;
                while i < syms.len() {
                    if i + 1 < syms.len() && syms[i] == left && syms[i + 1] == right {
                        next.push(merged_id);
                        i += 2;
                    } else {
                        next.push(syms[i]);
                        i += 1;
                    }
                }
                *updated.entry(next).or_insert(0) += freq;
            }
            word_counts = updated;
            merges.push(ByteBpeMerge {
                rank,
                left,
                right,
                merged: merged_id,
            });
        }

        let mut model = Self {
            schema_version: "manytongues.bytebpe.v1".to_string(),
            vocab_size: id_to_bytes.len(),
            id_to_bytes,
            merges,
            pair_ranks: HashMap::new(),
        };
        model.rebuild_index();
        model
    }

    /// Rebuilds the internal pair merge rank lookup (call after deserializing).
    pub fn rebuild_index(&mut self) {
        self.pair_ranks.clear();
        for m in &self.merges {
            self.pair_ranks.insert((m.left, m.right), (m.merged, m.rank));
        }
    }

    /// Encodes normalized text losslessly into Byte-Level BPE piece IDs.
    pub fn encode(&self, text: &str, script: ScriptCode) -> Vec<u32> {
        let norm = normalize_for_script(text, script);
        let mut out = Vec::new();
        for word in norm.split_whitespace() {
            let prefixed = format!("{SPIECE_UNDERLINE}{word}");
            let mut syms: Vec<u32> = prefixed.as_bytes().iter().map(|&b| u32::from(b)).collect();
            loop {
                let mut best: Option<(usize, u32, usize)> = None;
                for i in 0..syms.len().saturating_sub(1) {
                    if let Some(&(merged, rank)) = self.pair_ranks.get(&(syms[i], syms[i + 1]))
                        && best.map(|(_, _, br)| rank < br).unwrap_or(true)
                    {
                        best = Some((i, merged, rank));
                    }
                }
                let Some((idx, merged, _)) = best else {
                    break;
                };
                syms[idx] = merged;
                syms.remove(idx + 1);
            }
            out.extend(syms);
        }
        out
    }

    /// Decodes Byte-Level BPE IDs back into clean UTF-8 text (lossless for normalized input).
    pub fn decode(&self, ids: &[u32]) -> String {
        let mut raw = Vec::with_capacity(ids.len() * 2);
        for &id in ids {
            if let Some(bytes) = self.id_to_bytes.get(id as usize) {
                raw.extend_from_slice(bytes);
            }
        }
        let s = String::from_utf8_lossy(&raw);
        s.replace(SPIECE_UNDERLINE, " ").trim().to_string()
    }

    /// Summarizes learned piece length distribution in UTF-8 bytes.
    pub fn piece_length_histogram(&self) -> BTreeMap<usize, usize> {
        let mut hist = BTreeMap::new();
        for bytes in &self.id_to_bytes {
            *hist.entry(bytes.len()).or_insert(0) += 1;
        }
        hist
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_level_bpe_roundtrips_launch_and_unseen_scripts() {
        let corpus = vec![
            ("NovaCore reduces latency by 34.5% across shards.".to_string(), ScriptCode::Latn),
            ("NovaCore reduces latency across 12 shards.".to_string(), ScriptCode::Latn),
            ("Привет мир 42 перевод документов".to_string(), ScriptCode::Cyrl),
            ("Привет мир перевод документов".to_string(), ScriptCode::Cyrl),
            ("مرحبا بالعالم 42 ترجمة".to_string(), ScriptCode::Arab),
            ("नमस्ते दुनिया 42 अनुवाद".to_string(), ScriptCode::Deva),
        ];
        let bpe = ByteLevelBpeModel::train(&corpus, 340);
        assert!(bpe.vocab_size > 256);

        let en = "NovaCore reduces latency";
        let en_ids = bpe.encode(en, ScriptCode::Latn);
        assert_eq!(bpe.decode(&en_ids), en);

        // Unseen Bengali script must roundtrip losslessly via byte-level fallback
        let unseen = "বাংলা অনুবাদ পরীক্ষা 123";
        let unseen_ids = bpe.encode(unseen, ScriptCode::Beng);
        assert_eq!(bpe.decode(&unseen_ids), unseen);
    }
}
