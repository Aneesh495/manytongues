//! Vocabulary balance, token utilization entropy, and multi-script coverage diagnostics.

use std::collections::{BTreeMap, HashMap};

use manytongues_spec::{LanguageId, ScriptCode};
use manytongues_unicode::profile_scripts;
use serde::{Deserialize, Serialize};

use crate::unigram::UnigramVocab;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VocabHealthReport {
    pub total_pieces: usize,
    pub control_pieces: usize,
    pub active_subword_pieces: usize,
    pub pieces_by_script: BTreeMap<ScriptCode, usize>,
    pub utilization_ratio: f64,
    pub token_shannon_entropy: f64,
    pub unused_subword_count: usize,
}

/// Inspects vocabulary composition by writing system and empirical token utilization across samples.
pub fn analyze_vocab_health(
    vocab: &UnigramVocab,
    samples: &[(LanguageId, String)],
) -> VocabHealthReport {
    let mut pieces_by_script: BTreeMap<ScriptCode, usize> = BTreeMap::new();
    let mut control_pieces = 0usize;
    let mut active_subwords = 0usize;

    for p in &vocab.pieces {
        if p.is_control {
            control_pieces += 1;
            continue;
        }
        active_subwords += 1;
        let clean = p.piece.trim_start_matches('\u{2581}');
        let dom = profile_scripts(clean).dominant_script;
        *pieces_by_script.entry(dom).or_insert(0) += 1;
    }

    let mut counts: HashMap<u32, usize> = HashMap::new();
    let mut total_tokens = 0usize;
    for (lang, text) in samples {
        for id in vocab.encode(text, lang.script()) {
            if !vocab.is_control_id(id) {
                *counts.entry(id).or_insert(0) += 1;
                total_tokens += 1;
            }
        }
    }

    let mut entropy = 0.0f64;
    if total_tokens > 0 {
        for &c in counts.values() {
            let p = c as f64 / total_tokens as f64;
            entropy -= p * p.ln();
        }
    }

    let used = counts.len();
    VocabHealthReport {
        total_pieces: vocab.pieces.len(),
        control_pieces,
        active_subword_pieces: active_subwords,
        pieces_by_script,
        utilization_ratio: used as f64 / active_subwords.max(1) as f64,
        token_shannon_entropy: entropy,
        unused_subword_count: active_subwords.saturating_sub(used),
    }
}
