//! Comparative multi-script tokenization benchmark evaluating Unigram vs BPE vs Byte-BPE
//! on subword fertility, compression ratio, byte-fallback incidence, and cross-script parity.

use std::collections::{BTreeMap, HashMap};
use std::time::Instant;

use manytongues_spec::{LanguageId, ScriptCode};
use serde::{Deserialize, Serialize};

use crate::bpe::BpeModel;
use crate::bpe_trainer_v2::ByteLevelBpeModel;
use crate::unigram::UnigramVocab;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptTokenizerMetrics {
    pub language: LanguageId,
    pub script: ScriptCode,
    pub sample_sentences: usize,
    pub total_words: usize,
    pub total_chars: usize,
    pub unigram_tokens: usize,
    pub unigram_fertility: f64,
    pub unigram_chars_per_token: f64,
    pub unigram_byte_fallback_rate: f64,
    pub unigram_unk_rate: f64,
    pub char_bpe_tokens: usize,
    pub char_bpe_fertility: f64,
    pub byte_bpe_tokens: Option<usize>,
    pub byte_bpe_fertility: Option<f64>,
    pub roundtrip_exact_rate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenizerBenchmarkReport {
    pub vocab_size: usize,
    pub per_language: Vec<ScriptTokenizerMetrics>,
    pub cross_script_fertility_parity_ratio: f64,
    pub mean_unigram_fertility: f64,
    pub encode_throughput_tokens_per_sec: f64,
}

/// Runs a comparative subword segmentation benchmark over grouped language samples.
pub fn benchmark_tokenizers(
    samples_by_lang: &[(LanguageId, Vec<String>)],
    unigram: &UnigramVocab,
    char_bpe: &BpeModel,
    byte_bpe: Option<&ByteLevelBpeModel>,
) -> TokenizerBenchmarkReport {
    let t0 = Instant::now();
    let mut per_language = Vec::with_capacity(samples_by_lang.len());
    let mut total_unigram_tokens = 0usize;
    let mut script_fertilities: HashMap<ScriptCode, Vec<f64>> = HashMap::new();

    for (lang, sentences) in samples_by_lang {
        let script = lang.script();
        let mut total_words = 0usize;
        let mut total_chars = 0usize;
        let mut uni_tokens = 0usize;
        let mut uni_byte_fallbacks = 0usize;
        let mut uni_unks = 0usize;
        let mut bpe_tokens = 0usize;
        let mut byte_bpe_tokens = 0usize;
        let mut exact_roundtrips = 0usize;

        for s in sentences {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                continue;
            }
            let wc = trimmed.split_whitespace().count().max(1);
            total_words += wc;
            total_chars += trimmed.chars().count();

            let ids = unigram.encode(trimmed, script);
            uni_tokens += ids.len();
            total_unigram_tokens += ids.len();
            for &id in &ids {
                if id == unigram.special_ids.unk_id {
                    uni_unks += 1;
                } else if let Some(p) = unigram.pieces.get(id as usize)
                    && p.piece.starts_with("<0x")
                    && p.piece.ends_with('>')
                {
                    uni_byte_fallbacks += 1;
                }
            }

            let decoded = unigram.decode(&ids);
            if decoded.split_whitespace().collect::<Vec<_>>()
                == trimmed.split_whitespace().collect::<Vec<_>>()
            {
                exact_roundtrips += 1;
            }

            bpe_tokens += char_bpe.segment(trimmed, script).len();
            if let Some(bb) = byte_bpe {
                byte_bpe_tokens += bb.encode(trimmed, script).len();
            }
        }

        let n_sent = sentences.len().max(1);
        let words_f = total_words.max(1) as f64;
        let uni_f = uni_tokens.max(1) as f64;
        let fertility = uni_tokens as f64 / words_f;

        script_fertilities.entry(script).or_default().push(fertility);

        per_language.push(ScriptTokenizerMetrics {
            language: lang.clone(),
            script,
            sample_sentences: sentences.len(),
            total_words,
            total_chars,
            unigram_tokens: uni_tokens,
            unigram_fertility: fertility,
            unigram_chars_per_token: total_chars as f64 / uni_f,
            unigram_byte_fallback_rate: uni_byte_fallbacks as f64 / uni_f,
            unigram_unk_rate: uni_unks as f64 / uni_f,
            char_bpe_tokens: bpe_tokens,
            char_bpe_fertility: bpe_tokens as f64 / words_f,
            byte_bpe_tokens: byte_bpe.map(|_| byte_bpe_tokens),
            byte_bpe_fertility: byte_bpe.map(|_| byte_bpe_tokens as f64 / words_f),
            roundtrip_exact_rate: exact_roundtrips as f64 / n_sent as f64,
        });
    }

    let elapsed_secs = t0.elapsed().as_secs_f64().max(1e-6);
    let mean_per_script: BTreeMap<String, f64> = script_fertilities
        .into_iter()
        .map(|(s, vals)| {
            let avg = vals.iter().sum::<f64>() / vals.len().max(1) as f64;
            (format!("{s:?}"), avg)
        })
        .collect();

    let min_fert = mean_per_script
        .values()
        .copied()
        .fold(f64::INFINITY, f64::min);
    let max_fert = mean_per_script.values().copied().fold(0.0_f64, f64::max);
    let parity_ratio = if min_fert.is_finite() && min_fert > 0.0 {
        max_fert / min_fert
    } else {
        1.0
    };
    let mean_fertility = if per_language.is_empty() {
        0.0
    } else {
        per_language.iter().map(|m| m.unigram_fertility).sum::<f64>() / per_language.len() as f64
    };

    TokenizerBenchmarkReport {
        vocab_size: unigram.vocab_size,
        per_language,
        cross_script_fertility_parity_ratio: parity_ratio,
        mean_unigram_fertility: mean_fertility,
        encode_throughput_tokens_per_sec: total_unigram_tokens as f64 / elapsed_secs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unigram::TrainerConfig;
    use manytongues_spec::LanguageRegistry;

    #[test]
    fn benchmarks_unigram_vs_bpe_across_scripts() {
        let reg = LanguageRegistry::launch_default();
        let corpus = vec![
            ("NovaCore v2.4 reduces inference latency across partitions.".to_string(), ScriptCode::Latn),
            ("La latence reste stricte sur toutes les partitions.".to_string(), ScriptCode::Latn),
            ("Привет мир документ перевод систем".to_string(), ScriptCode::Cyrl),
            ("مرحبا بالعالم ترجمة المستندات".to_string(), ScriptCode::Arab),
            ("नमस्ते दुनिया दस्तावेज़ अनुवाद".to_string(), ScriptCode::Deva),
        ];
        let uni = UnigramVocab::train_from_sentences(
            &corpus,
            &reg,
            &TrainerConfig {
                vocab_size: 512,
                min_piece_count: 1,
                ..Default::default()
            },
        )
        .unwrap();
        let bpe = BpeModel::train(&corpus, 80);
        let bbpe = ByteLevelBpeModel::train(&corpus, 320);

        let grouped = vec![
            (LanguageId::parse("eng_Latn").unwrap(), vec!["NovaCore reduces latency".to_string()]),
            (LanguageId::parse("rus_Cyrl").unwrap(), vec!["Привет мир перевод".to_string()]),
            (LanguageId::parse("arb_Arab").unwrap(), vec!["مرحبا بالعالم ترجمة".to_string()]),
            (LanguageId::parse("hin_Deva").unwrap(), vec!["नमस्ते दुनिया अनुवाद".to_string()]),
        ];
        let rep = benchmark_tokenizers(&grouped, &uni, &bpe, Some(&bbpe));
        assert_eq!(rep.per_language.len(), 4);
        assert!(rep.cross_script_fertility_parity_ratio >= 1.0);
        assert!(rep.encode_throughput_tokens_per_sec > 0.0);
    }
}
