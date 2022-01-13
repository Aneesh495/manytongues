//! Server-side glossary validation, duplicate/conflict detector, and
//! bilingual pair audit endpoints.

use std::collections::{HashMap, HashSet};

use manytongues_spec::GlossaryRule;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct ValidateGlossaryRequest {
    pub rules: Vec<GlossaryRule>,
}

#[derive(Debug, Clone, Serialize)]
pub struct GlossaryConflict {
    pub source_term: String,
    pub pair: String,
    pub target_terms: Vec<String>,
    pub severity: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ValidateGlossaryResponse {
    pub valid: bool,
    pub total_rules: usize,
    pub duplicate_ids: Vec<String>,
    pub empty_terms: usize,
    pub conflicts: Vec<GlossaryConflict>,
}

/// Validates glossary rules for empty source/target strings, duplicate rule IDs,
/// and conflicting mappings (`(source_lang, target_lang, normalized_source) -> multiple targets`).
pub fn validate_glossary_rules(rules: &[GlossaryRule]) -> ValidateGlossaryResponse {
    let mut seen_ids = HashSet::new();
    let mut duplicate_ids = Vec::new();
    let mut empty_terms = 0usize;
    let mut mapping: HashMap<(String, String, String), Vec<String>> = HashMap::new();

    for rule in rules {
        if !seen_ids.insert(rule.id.clone()) {
            duplicate_ids.push(rule.id.clone());
        }
        let s = rule.source_term.trim();
        let t = rule.target_term.trim();
        if s.is_empty() || t.is_empty() {
            empty_terms += 1;
            continue;
        }
        let key_term = if rule.case_sensitive {
            s.to_string()
        } else {
            s.to_lowercase()
        };
        let key = (
            rule.source_lang
                .as_ref()
                .map(|l| l.0.as_str())
                .unwrap_or("*")
                .to_string(),
            rule.target_lang
                .as_ref()
                .map(|l| l.0.as_str())
                .unwrap_or("*")
                .to_string(),
            key_term,
        );
        let entry = mapping.entry(key).or_default();
        if !entry.iter().any(|existing| existing == t) {
            entry.push(t.to_string());
        }
    }

    let mut conflicts = Vec::new();
    for ((src_lang, tgt_lang, src_term), targets) in mapping {
        if targets.len() > 1 {
            conflicts.push(GlossaryConflict {
                source_term: src_term,
                pair: format!("{src_lang}->{tgt_lang}"),
                target_terms: targets,
                severity: "conflict_ambiguous_target".to_string(),
            });
        }
    }
    conflicts.sort_by(|a, b| a.pair.cmp(&b.pair).then_with(|| a.source_term.cmp(&b.source_term)));

    let valid = duplicate_ids.is_empty() && empty_terms == 0 && conflicts.is_empty();
    ValidateGlossaryResponse {
        valid,
        total_rules: rules.len(),
        duplicate_ids,
        empty_terms,
        conflicts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::LanguageId;

    #[test]
    fn detects_glossary_conflicts_and_empty_entries() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let rules = vec![
            GlossaryRule {
                id: "r1".to_string(),
                source_term: "shards".to_string(),
                target_term: "partitions".to_string(),
                source_lang: Some(en.clone()),
                target_lang: Some(fr.clone()),
                case_sensitive: false,
                protected_brand: false,
                notes: None,
            },
            GlossaryRule {
                id: "r2".to_string(),
                source_term: "Shards".to_string(),
                target_term: "fragments".to_string(),
                source_lang: Some(en),
                target_lang: Some(fr),
                case_sensitive: false,
                protected_brand: false,
                notes: None,
            },
        ];
        let res = validate_glossary_rules(&rules);
        assert!(!res.valid);
        assert_eq!(res.conflicts.len(), 1);
        assert_eq!(res.conflicts[0].target_terms.len(), 2);
    }
}
