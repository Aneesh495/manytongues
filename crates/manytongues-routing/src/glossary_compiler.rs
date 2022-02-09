//! Priority-ordered longest-match multi-term glossary scanner supporting
//! protected brands, word-boundary isolation, and non-overlapping span emission.

use manytongues_spec::{GlossaryRule, LanguageId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompiledGlossaryMatch {
    pub rule_id: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub matched_source: String,
    pub target_term: String,
    pub protected_brand: bool,
}

#[derive(Debug, Clone)]
pub struct CompiledGlossaryIndex {
    rules: Vec<GlossaryRule>,
}

impl CompiledGlossaryIndex {
    /// Compiles and sorts applicable rules by `(protected_brand DESC, term_len DESC)` for longest match.
    pub fn compile(
        rules: &[GlossaryRule],
        src_lang: Option<&LanguageId>,
        tgt_lang: &LanguageId,
    ) -> Self {
        let mut applicable: Vec<GlossaryRule> = rules
            .iter()
            .filter(|r| {
                let src_ok = match (&r.source_lang, src_lang) {
                    (Some(rs), Some(sl)) => rs == sl,
                    (Some(_), None) => false,
                    (None, _) => true,
                };
                let tgt_ok = r
                    .target_lang
                    .as_ref()
                    .map(|rt| rt == tgt_lang)
                    .unwrap_or(true);
                src_ok && tgt_ok && !r.source_term.trim().is_empty()
            })
            .cloned()
            .collect();

        applicable.sort_by(|a, b| {
            b.protected_brand
                .cmp(&a.protected_brand)
                .then_with(|| b.source_term.len().cmp(&a.source_term.len()))
        });
        Self { rules: applicable }
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }

    /// Scans `source_text` and emits non-overlapping longest-match glossary spans.
    pub fn extract_priority_matches(&self, source_text: &str) -> Vec<CompiledGlossaryMatch> {
        let mut occupied = vec![false; source_text.len()];
        let mut matches = Vec::new();
        let lower_src = source_text.to_lowercase();

        for rule in &self.rules {
            let term = rule.source_term.trim();
            let (hay, needle) = if rule.case_sensitive {
                (source_text, term.to_string())
            } else {
                (lower_src.as_str(), term.to_lowercase())
            };
            if needle.is_empty() {
                continue;
            }

            let mut offset = 0usize;
            while offset < hay.len() {
                let Some(rel) = hay[offset..].find(&needle) else {
                    break;
                };
                let start = offset + rel;
                let end = start + needle.len();
                if end <= source_text.len()
                    && is_word_boundary(source_text, start, end)
                    && !occupied[start..end].iter().any(|&b| b)
                {
                    for b in &mut occupied[start..end] {
                        *b = true;
                    }
                    let surface = source_text
                        .get(start..end)
                        .unwrap_or(term)
                        .to_string();
                    matches.push(CompiledGlossaryMatch {
                        rule_id: rule.id.clone(),
                        start_byte: start,
                        end_byte: end,
                        matched_source: surface,
                        target_term: rule.target_term.clone(),
                        protected_brand: rule.protected_brand,
                    });
                }
                offset = start + needle.len().max(1);
            }
        }

        matches.sort_by_key(|m| m.start_byte);
        matches
    }
}

fn is_word_boundary(text: &str, start: usize, end: usize) -> bool {
    let left_ok = start == 0
        || text[..start]
            .chars()
            .next_back()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true);
    let right_ok = end >= text.len()
        || text[end..]
            .chars()
            .next()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true);
    left_ok && right_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_longest_non_overlapping_glossary_spans() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let rules = vec![
            GlossaryRule {
                id: "short".to_string(),
                source_term: "latency".to_string(),
                target_term: "latence".to_string(),
                source_lang: Some(en.clone()),
                target_lang: Some(fr.clone()),
                case_sensitive: false,
                protected_brand: false,
                notes: None,
            },
            GlossaryRule {
                id: "long".to_string(),
                source_term: "latency budget".to_string(),
                target_term: "budget de latence".to_string(),
                source_lang: Some(en.clone()),
                target_lang: Some(fr.clone()),
                case_sensitive: false,
                protected_brand: false,
                notes: None,
            },
        ];
        let idx = CompiledGlossaryIndex::compile(&rules, Some(&en), &fr);
        let hits = idx.extract_priority_matches("Enforce strict latency budget now.");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].rule_id, "long");
        assert_eq!(hits[0].target_term, "budget de latence");
    }
}
