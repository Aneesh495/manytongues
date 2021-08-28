//! Document-level exact and SimHash near-duplicate deduplication plus split-leakage checks.

use std::collections::{HashMap, HashSet};

use manytongues_spec::{ErrorCode, ManyTonguesError, Result, ScriptCode};
use manytongues_unicode::normalize_for_script;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::io::ParallelRecord;

/// Summary statistics from deduplication pass.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DedupStats {
    pub total_seen: usize,
    pub kept: usize,
    pub exact_pair_dups: usize,
    pub near_source_dups: usize,
    pub doc_dups: usize,
}

/// Computes normalized canonical SHA-256 fingerprint for a text string.
pub fn normalized_sha256(text: &str, script: ScriptCode) -> String {
    let norm = normalize_for_script(text, script).to_lowercase();
    hex::encode(Sha256::digest(norm.as_bytes()))
}

/// Computes a 64-bit SimHash over character 3-grams for fast near-duplicate detection.
pub fn simhash64(text: &str) -> u64 {
    let lower = text.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    if chars.is_empty() {
        return 0;
    }
    let mut accum = [0i32; 64];
    let step_len = chars.len().min(3);
    for i in 0..=chars.len().saturating_sub(step_len) {
        let gram: String = chars[i..i + step_len].iter().collect();
        let h = fnv1a_64(gram.as_bytes());
        for (bit, acc) in accum.iter_mut().enumerate() {
            if (h >> bit) & 1 == 1 {
                *acc += 1;
            } else {
                *acc -= 1;
            }
        }
    }
    let mut out = 0u64;
    for (bit, &acc) in accum.iter().enumerate() {
        if acc >= 0 {
            out |= 1u64 << bit;
        }
    }
    out
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

/// Banded LSH + exact hash deduplicator over parallel sentence pairs and document IDs.
pub struct Deduplicator {
    max_hamming: u32,
    seen_exact_pairs: HashSet<String>,
    seen_docs: HashSet<String>,
    band_buckets: [HashMap<u16, Vec<u64>>; 4],
}

impl Deduplicator {
    pub fn new(max_hamming: u32) -> Self {
        Self {
            max_hamming,
            seen_exact_pairs: HashSet::new(),
            seen_docs: HashSet::new(),
            band_buckets: [
                HashMap::new(),
                HashMap::new(),
                HashMap::new(),
                HashMap::new(),
            ],
        }
    }

    /// Deduplicates a stream of parallel records by document key, normalized pair hash, and SimHash.
    pub fn deduplicate(&mut self, records: Vec<ParallelRecord>) -> (Vec<ParallelRecord>, DedupStats) {
        let mut stats = DedupStats {
            total_seen: records.len(),
            ..Default::default()
        };
        let mut kept = Vec::with_capacity(records.len());

        for rec in records {
            if let Some(doc_id) = &rec.doc_id {
                let doc_key = format!("{}:{}:{}", doc_id, rec.source_lang, rec.target_lang);
                if rec.segment_index == 0 && !self.seen_docs.insert(doc_key) {
                    // Duplicate document head: skip whole doc duplication when identical doc_id recurs
                    stats.doc_dups += 1;
                    continue;
                }
            }

            let src_hash = normalized_sha256(&rec.source_text, rec.source_lang.script());
            let tgt_hash = normalized_sha256(&rec.target_text, rec.target_lang.script());
            let pair_key = format!("{}:{}:{src_hash}:{tgt_hash}", rec.source_lang, rec.target_lang);
            if !self.seen_exact_pairs.insert(pair_key) {
                stats.exact_pair_dups += 1;
                continue;
            }

            let sh = simhash64(&format!(
                "{}->{}|{}",
                rec.source_lang, rec.target_lang, rec.source_text
            ));
            if self.is_near_duplicate(sh) {
                stats.near_source_dups += 1;
                continue;
            }
            self.insert_simhash(sh);
            stats.kept += 1;
            kept.push(rec);
        }

        (kept, stats)
    }

    fn is_near_duplicate(&self, sh: u64) -> bool {
        for band in 0..4 {
            let key = ((sh >> (band * 16)) & 0xFFFF) as u16;
            if let Some(cands) = self.band_buckets[band].get(&key) {
                for &existing in cands {
                    if (sh ^ existing).count_ones() <= self.max_hamming {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn insert_simhash(&mut self, sh: u64) {
        for band in 0..4 {
            let key = ((sh >> (band * 16)) & 0xFFFF) as u16;
            self.band_buckets[band].entry(key).or_default().push(sh);
        }
    }
}

/// Verifies strictly zero sentence-hash overlap between training records and held-out dev/test splits.
pub fn verify_no_split_leakage(
    train: &[ParallelRecord],
    eval: &[ParallelRecord],
) -> Result<()> {
    let mut train_hashes = HashSet::with_capacity(train.len() * 2);
    for rec in train {
        train_hashes.insert(normalized_sha256(&rec.source_text, rec.source_lang.script()));
        train_hashes.insert(normalized_sha256(&rec.target_text, rec.target_lang.script()));
    }
    for (idx, rec) in eval.iter().enumerate() {
        let sh = normalized_sha256(&rec.source_text, rec.source_lang.script());
        let th = normalized_sha256(&rec.target_text, rec.target_lang.script());
        if train_hashes.contains(&sh) || train_hashes.contains(&th) {
            return Err(ManyTonguesError::new(
                ErrorCode::CorpusLeakageDetected,
                format!(
                    "Eval record {idx} ({}->{}) overlaps with training set",
                    rec.source_lang, rec.target_lang
                ),
            )
            .with_remediation("Re-run deduplication and split freezing before training"));
        }
    }
    Ok(())
}
