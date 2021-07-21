//! Independent tokenization and lexicon evaluator decoupling subword quality
//! and lexicon coverage from downstream neural model checkpoints.

use std::collections::{BTreeMap, HashSet};

use manytongues_spec::{GlossaryRule, LanguageId, ScriptCode};
use serde::{Deserialize, Serialize};

use crate::bpe::BpeModel;
use crate::specials::ControlTokenSet;
use crate::unigram::UnigramVocab;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LanguageTokenStats {
    pub language: LanguageId,
    pub script: ScriptCode,
    pub sentences: usize,
    pub words: usize,
    pub unigram_tokens: usize,
    pub unigram_fertility: f64,
    pub byte_fallback_rate: f64,
    pub bpe_tokens: Option<usize>,
    pub bpe_fertility: Option<f64>,
    pub exact_round_trip_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LexiconCoverageReport {
    pub total_terms: usize,
    pub single_piece_source_terms: usize,
    pub single_piece_target_terms: usize,
    pub avg_target_subwords_per_term: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenizationEvalReport {
    pub vocab_size: usize,
    pub per_language: BTreeMap<String, LanguageTokenStats>,
    pub lexicon_coverage: LexiconCoverageReport,
}

/// Evaluates Unigram (and optional BPE) fertility, byte fallback rate, round-trip accuracy,
/// and glossary term fragmentation across languages independently of any NMT model.
pub fn evaluate_tokenization(
    vocab: &UnigramVocab,
    bpe: Option<&BpeModel>,
    samples: &[(LanguageId, String)],
    glossary: &[GlossaryRule],
) -> TokenizationEvalReport {
    let mut grouped: BTreeMap<String, Vec<(LanguageId, String)>> = BTreeMap::new();
    for (lang, text) in samples {
        grouped
            .entry(lang.0.clone())
            .or_default()
            .push((lang.clone(), text.clone()));
    }

    let mut per_language = BTreeMap::new();
    for (lang_key, rows) in grouped {
        let script = rows[0].0.script();
        let mut total_words = 0usize;
        let mut uni_tokens = 0usize;
        let mut byte_fallbacks = 0usize;
        let mut bpe_tokens = 0usize;
        let mut exact_rt = 0usize;

        for (_, text) in &rows {
            let words = text.split_whitespace().count().max(1);
            total_words += words;
            let ids = vocab.encode(text, script);
            uni_tokens += ids.len();
            for &id in &ids {
                if let Some(tok) = vocab.id_to_token(id)
                    && ControlTokenSet::parse_byte_token(tok).is_some()
                {
                    byte_fallbacks += 1;
                }
            }
            let decoded = vocab.decode(&ids);
            if decoded.split_whitespace().collect::<Vec<_>>()
                == text.split_whitespace().collect::<Vec<_>>()
            {
                exact_rt += 1;
            }
            if let Some(bpe_model) = bpe {
                bpe_tokens += bpe_model.segment(text, script).len();
            }
        }

        let n_sents = rows.len().max(1);
        per_language.insert(
            lang_key,
            LanguageTokenStats {
                language: rows[0].0.clone(),
                script,
                sentences: rows.len(),
                words: total_words,
                unigram_tokens: uni_tokens,
                unigram_fertility: uni_tokens as f64 / total_words.max(1) as f64,
                byte_fallback_rate: byte_fallbacks as f64 / uni_tokens.max(1) as f64,
                bpe_tokens: bpe.map(|_| bpe_tokens),
                bpe_fertility: bpe.map(|_| bpe_tokens as f64 / total_words.max(1) as f64),
                exact_round_trip_rate: exact_rt as f64 / n_sents as f64,
            },
        );
    }

    let mut seen_terms = HashSet::new();
    let mut single_src = 0usize;
    let mut single_tgt = 0usize;
    let mut tgt_subwords_sum = 0usize;
    let mut unique_rules = 0usize;

    for rule in glossary {
        if !seen_terms.insert((rule.source_term.clone(), rule.target_term.clone())) {
            continue;
        }
        unique_rules += 1;
        let src_script = rule
            .source_lang
            .as_ref()
            .map(|l| l.script())
            .unwrap_or(ScriptCode::Latn);
        let tgt_script = rule
            .target_lang
            .as_ref()
            .map(|l| l.script())
            .unwrap_or(ScriptCode::Latn);
        let s_ids = vocab.encode(&rule.source_term, src_script);
        let t_ids = vocab.encode(&rule.target_term, tgt_script);
        if s_ids.len() <= 1 {
            single_src += 1;
        }
        if t_ids.len() <= 1 {
            single_tgt += 1;
        }
        tgt_subwords_sum += t_ids.len();
    }

    TokenizationEvalReport {
        vocab_size: vocab.vocab_size,
        per_language,
        lexicon_coverage: LexiconCoverageReport {
            total_terms: unique_rules,
            single_piece_source_terms: single_src,
            single_piece_target_terms: single_tgt,
            avg_target_subwords_per_term: if unique_rules > 0 {
                tgt_subwords_sum as f64 / unique_rules as f64
            } else {
                0.0
            },
        },
    }
}
