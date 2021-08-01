//! Simple character n-gram + token Jaccard retrieval Translation Memory (TM) baseline
//! used for fair held-out comparison against the neural encoder-decoder model.

use std::collections::{HashMap, HashSet};

use manytongues_spec::LanguageId;
use manytongues_unicode::normalize_for_script;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TmEntry {
    pub source_text: String,
    pub target_text: String,
    pub tokens: HashSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalMatch {
    pub matched_source: String,
    pub target_text: String,
    pub similarity: f32,
}

/// In-memory indexed retrieval Translation Memory partitioned by `(source_lang, target_lang)`.
#[derive(Debug, Clone, Default)]
pub struct TranslationMemory {
    by_pair: HashMap<(String, String), Vec<TmEntry>>,
}

impl TranslationMemory {
    pub fn insert(&mut self, src_lang: &LanguageId, tgt_lang: &LanguageId, source: &str, target: &str) {
        let norm = normalize_for_script(source, src_lang.script()).to_lowercase();
        let tokens = extract_char_trigrams(&norm);
        self.by_pair
            .entry((src_lang.0.clone(), tgt_lang.0.clone()))
            .or_default()
            .push(TmEntry {
                source_text: source.to_string(),
                target_text: target.to_string(),
                tokens,
            });
    }

    pub fn entry_count(&self) -> usize {
        self.by_pair.values().map(Vec::len).sum()
    }

    /// Retrieves the closest training memory target for a given query sentence.
    pub fn query(
        &self,
        src_lang: &LanguageId,
        tgt_lang: &LanguageId,
        query: &str,
    ) -> Option<RetrievalMatch> {
        let entries = self.by_pair.get(&(src_lang.0.clone(), tgt_lang.0.clone()))?;
        let norm = normalize_for_script(query, src_lang.script()).to_lowercase();
        let q_grams = extract_char_trigrams(&norm);
        if q_grams.is_empty() {
            return None;
        }

        let mut best: Option<(f32, &TmEntry)> = None;
        for entry in entries {
            let inter = q_grams.intersection(&entry.tokens).count() as f32;
            let union = (q_grams.len() + entry.tokens.len()) as f32 - inter;
            let sim = if union > 0.0 { inter / union } else { 0.0 };
            if best.map(|(bs, _)| sim > bs).unwrap_or(true) {
                best = Some((sim, entry));
            }
        }

        best.map(|(similarity, entry)| RetrievalMatch {
            matched_source: entry.source_text.clone(),
            target_text: entry.target_text.clone(),
            similarity,
        })
    }
}

fn extract_char_trigrams(text: &str) -> HashSet<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut set = HashSet::new();
    if chars.len() < 3 {
        if !text.is_empty() {
            set.insert(text.to_string());
        }
        return set;
    }
    for w in chars.windows(3) {
        set.insert(w.iter().collect());
    }
    set
}
