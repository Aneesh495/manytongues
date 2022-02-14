//! Measures subword vocabulary sharing across language pairs (e.g. Romance cognates,
//! Cyrillic cognates, cross-script numeric/technical tokens) to quantify multilingual transfer.

use std::collections::HashSet;

use manytongues_spec::LanguageId;
use serde::{Deserialize, Serialize};

use crate::unigram::UnigramVocab;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossLingualSharingReport {
    pub pair: String,
    pub lang_a_unique_pieces: usize,
    pub lang_b_unique_pieces: usize,
    pub shared_non_control_pieces: usize,
    pub jaccard_overlap: f64,
    pub sample_shared_pieces: Vec<String>,
}

/// Computes unique subword piece overlap between sample corpora in `lang_a` and `lang_b`.
pub fn compute_crosslingual_token_sharing(
    vocab: &UnigramVocab,
    lang_a: &LanguageId,
    samples_a: &[String],
    lang_b: &LanguageId,
    samples_b: &[String],
) -> CrossLingualSharingReport {
    let mut set_a = HashSet::new();
    for s in samples_a {
        for id in vocab.encode(s, lang_a.script()) {
            if let Some(p) = vocab.pieces.get(id as usize)
                && !p.is_control
            {
                set_a.insert(p.piece.clone());
            }
        }
    }

    let mut set_b = HashSet::new();
    for s in samples_b {
        for id in vocab.encode(s, lang_b.script()) {
            if let Some(p) = vocab.pieces.get(id as usize)
                && !p.is_control
            {
                set_b.insert(p.piece.clone());
            }
        }
    }

    let shared: Vec<String> = set_a.intersection(&set_b).cloned().collect();
    let union_n = set_a.union(&set_b).count();
    let mut sample_shared_pieces = shared.clone();
    sample_shared_pieces.sort();
    sample_shared_pieces.truncate(15);

    CrossLingualSharingReport {
        pair: format!("{}<->{}", lang_a.0, lang_b.0),
        lang_a_unique_pieces: set_a.len(),
        lang_b_unique_pieces: set_b.len(),
        shared_non_control_pieces: shared.len(),
        jaccard_overlap: shared.len() as f64 / union_n.max(1) as f64,
        sample_shared_pieces,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unigram::TrainerConfig;
    use manytongues_spec::{LanguageRegistry, ScriptCode};

    #[test]
    fn measures_higher_overlap_among_cognate_latin_languages() {
        let reg = LanguageRegistry::launch_default();
        let corpus = vec![
            ("NovaCore version latency partitions".to_string(), ScriptCode::Latn),
            ("NovaCore version latence partitions".to_string(), ScriptCode::Latn),
            ("Привет мир перевод документов".to_string(), ScriptCode::Cyrl),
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

        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let ru = LanguageId::parse("rus_Cyrl").unwrap();

        let en_fr = compute_crosslingual_token_sharing(
            &v,
            &en,
            &["NovaCore latency partitions".to_string()],
            &fr,
            &["NovaCore latence partitions".to_string()],
        );
        let en_ru = compute_crosslingual_token_sharing(
            &v,
            &en,
            &["NovaCore latency partitions".to_string()],
            &ru,
            &["Привет мир документов".to_string()],
        );
        assert!(en_fr.jaccard_overlap > en_ru.jaccard_overlap);
    }
}
