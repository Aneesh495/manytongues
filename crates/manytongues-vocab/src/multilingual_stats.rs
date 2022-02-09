//! Vocabulary composition, script-allocation equity, control-token census, and
//! piece Shannon entropy diagnostics across the shared multilingual Unigram table.

use std::collections::BTreeMap;

use manytongues_spec::ScriptCode;
use manytongues_unicode::classify_char_script;
use serde::{Deserialize, Serialize};

use crate::specials::SPIECE_UNDERLINE;
use crate::unigram::UnigramVocab;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VocabScriptShareReport {
    pub vocab_size: usize,
    pub control_tokens: usize,
    pub byte_fallback_tokens: usize,
    pub subword_tokens: usize,
    pub pieces_per_script: BTreeMap<String, usize>,
    pub mean_piece_chars: f64,
    pub unigram_entropy_nats: f64,
    pub multi_script_pieces: usize,
}

/// Audits how learned vocabulary capacity is partitioned across control symbols, raw UTF-8
/// byte fallbacks, and script families (`Latn`, `Cyrl`, `Arab`, `Deva`, `Grek`, etc.).
pub fn analyze_piece_script_affinity(vocab: &UnigramVocab) -> VocabScriptShareReport {
    let mut control_tokens = 0usize;
    let mut byte_fallback_tokens = 0usize;
    let mut subword_tokens = 0usize;
    let mut pieces_per_script: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_chars = 0usize;
    let mut multi_script_pieces = 0usize;

    let mut prob_sum = 0.0_f64;
    let mut entropy = 0.0_f64;

    for piece in &vocab.pieces {
        if piece.piece.starts_with("<0x") && piece.piece.ends_with('>') {
            byte_fallback_tokens += 1;
            continue;
        }
        if piece.is_control {
            control_tokens += 1;
            continue;
        }
        subword_tokens += 1;

        let p = piece.log_prob.exp().clamp(1e-12, 1.0);
        prob_sum += p;
        entropy -= p * p.ln();

        let stripped = piece.piece.trim_start_matches(SPIECE_UNDERLINE);
        total_chars += stripped.chars().count();

        let mut scripts_seen = std::collections::HashSet::new();
        for ch in stripped.chars() {
            if ch.is_alphabetic() {
                let sc = classify_char_script(ch);
                if sc != ScriptCode::Unknown {
                    scripts_seen.insert(sc);
                }
            }
        }
        if scripts_seen.len() > 1 {
            multi_script_pieces += 1;
        }
        if let Some(&primary_sc) = scripts_seen.iter().next() {
            *pieces_per_script
                .entry(format!("{primary_sc:?}"))
                .or_insert(0) += 1;
        } else {
            *pieces_per_script
                .entry("PunctNumeric".to_string())
                .or_insert(0) += 1;
        }
    }

    let _ = prob_sum;
    VocabScriptShareReport {
        vocab_size: vocab.vocab_size,
        control_tokens,
        byte_fallback_tokens,
        subword_tokens,
        pieces_per_script,
        mean_piece_chars: total_chars as f64 / subword_tokens.max(1) as f64,
        unigram_entropy_nats: entropy,
        multi_script_pieces,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unigram::TrainerConfig;
    use manytongues_spec::LanguageRegistry;

    #[test]
    fn analyzes_script_share_across_trained_vocab() {
        let reg = LanguageRegistry::launch_default();
        let corpus = vec![
            ("NovaCore reduces latency cleanly.".to_string(), ScriptCode::Latn),
            ("Привет мир перевод документов".to_string(), ScriptCode::Cyrl),
            ("مرحبا بالعالم ترجمة".to_string(), ScriptCode::Arab),
            ("नमस्ते दुनिया अनुवाद".to_string(), ScriptCode::Deva),
        ];
        let v = UnigramVocab::train_from_sentences(
            &corpus,
            &reg,
            &TrainerConfig {
                vocab_size: 512,
                min_piece_count: 1,
                ..Default::default()
            },
        )
        .unwrap();
        let rep = analyze_piece_script_affinity(&v);
        assert_eq!(rep.vocab_size, v.vocab_size);
        assert!(rep.byte_fallback_tokens >= 256);
        assert!(rep.subword_tokens > 0);
        assert!(rep.unigram_entropy_nats > 0.0);
    }
}
