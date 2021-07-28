//! Glossary constraint trie/matcher, jargon file parser (CSV/TSV/JSON),
//! protected brand preservation, and post-decode adherence auditing.

use manytongues_spec::{
    ErrorCode, GlossaryRule, GlossaryViolation, LanguageId, ManyTonguesError, Result,
};
use serde::{Deserialize, Serialize};

/// Planned glossary substitutions applied before decoding and verified afterward.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GlossaryPlan {
    pub active_rules: Vec<GlossaryRule>,
    pub annotated_source: String,
    pub slot_bindings: Vec<(String, GlossaryRule)>,
}

/// Parses a JSON array of `GlossaryRule` objects.
pub fn parse_glossary_json(raw: &str) -> Result<Vec<GlossaryRule>> {
    let rules: Vec<GlossaryRule> = serde_json::from_str(raw).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::InvalidGlossaryEntry,
            format!("Invalid glossary JSON: {e}"),
        )
    })?;
    validate_glossary_rules(&rules)?;
    Ok(rules)
}

/// Parses a CSV or TSV jargon file (`source_term,target_term[,source_lang,target_lang,protected_brand]`).
pub fn parse_glossary_tsv_or_csv(raw: &str) -> Result<Vec<GlossaryRule>> {
    let mut rules = Vec::new();
    for (idx, line) in raw.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if idx == 0 && trimmed.to_lowercase().starts_with("source_term") {
            continue;
        }
        let delim = if trimmed.contains('\t') { '\t' } else { ',' };
        let cols: Vec<&str> = trimmed.split(delim).map(str::trim).collect();
        if cols.len() < 2 || cols[0].is_empty() || cols[1].is_empty() {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidGlossaryEntry,
                format!("Glossary line {} must contain at least source_term and target_term", idx + 1),
            ));
        }
        let src_lang = cols
            .get(2)
            .filter(|s| !s.is_empty())
            .map(|s| LanguageId::parse(s))
            .transpose()?;
        let tgt_lang = cols
            .get(3)
            .filter(|s| !s.is_empty())
            .map(|s| LanguageId::parse(s))
            .transpose()?;
        let protected_brand = cols
            .get(4)
            .map(|s| matches!(s.to_lowercase().as_str(), "true" | "1" | "yes" | "brand"))
            .unwrap_or(false);

        rules.push(GlossaryRule {
            id: format!("jargon_{}", idx + 1),
            source_term: cols[0].to_string(),
            target_term: cols[1].to_string(),
            source_lang: src_lang,
            target_lang: tgt_lang,
            case_sensitive: protected_brand,
            protected_brand,
            notes: None,
        });
    }
    validate_glossary_rules(&rules)?;
    Ok(rules)
}

fn validate_glossary_rules(rules: &[GlossaryRule]) -> Result<()> {
    for r in rules {
        if r.source_term.trim().is_empty() || r.target_term.trim().is_empty() {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidGlossaryEntry,
                format!("Glossary rule '{}' has empty source or target term", r.id),
            ));
        }
    }
    Ok(())
}

/// Identifies matching glossary terms in `source_text` (longest match first) and maps them
/// onto explicit reversible slot placeholders `⟦TERM:k⟧` so constrained decoding preserves them.
pub fn prepare_glossary_substitutions(
    source_text: &str,
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
    rules: &[GlossaryRule],
) -> GlossaryPlan {
    let mut applicable: Vec<GlossaryRule> = rules
        .iter()
        .filter(|r| {
            r.source_lang.as_ref().map(|l| l == src_lang).unwrap_or(true)
                && r.target_lang.as_ref().map(|l| l == tgt_lang).unwrap_or(true)
        })
        .cloned()
        .collect();
    // Longest source terms first to resolve multi-word overrides deterministically
    applicable.sort_by(|a, b| b.source_term.len().cmp(&a.source_term.len()));

    let mut annotated = source_text.to_string();
    let mut active_rules = Vec::new();
    let mut slot_bindings = Vec::new();

    for rule in applicable {
        let matched = if rule.case_sensitive {
            find_word_boundary_match(&annotated, &rule.source_term, true)
        } else {
            find_word_boundary_match(&annotated, &rule.source_term, false)
        };
        if let Some((start, end)) = matched {
            let slot = format!("⟦TERM:{}⟧", slot_bindings.len());
            annotated.replace_range(start..end, &slot);
            active_rules.push(rule.clone());
            slot_bindings.push((slot, rule));
        }
    }

    GlossaryPlan {
        active_rules,
        annotated_source: annotated,
        slot_bindings,
    }
}

/// Rehydrates glossary slots in decoded output and audits whether every active rule is present.
pub fn apply_glossary_constraints(
    decoded_target: &str,
    plan: &GlossaryPlan,
    enforce: bool,
) -> (String, Vec<GlossaryViolation>) {
    let mut out = decoded_target.to_string();
    let mut checks = Vec::with_capacity(plan.slot_bindings.len());

    for (slot, rule) in &plan.slot_bindings {
        let mut enforcement_applied = "none".to_string();
        if out.contains(slot) {
            out = out.replace(slot, &rule.target_term);
            enforcement_applied = "slot_rehydration".to_string();
        } else if !contains_term(&out, &rule.target_term, rule.case_sensitive) && enforce {
            // If decoder dropped the slot, try replacing lingering source_term or append constraint
            if let Some((s, e)) = find_word_boundary_match(&out, &rule.source_term, rule.case_sensitive) {
                out.replace_range(s..e, &rule.target_term);
                enforcement_applied = "post_decode_lexical_override".to_string();
            } else {
                if !out.is_empty() && !out.ends_with(' ') {
                    out.push(' ');
                }
                out.push_str(&rule.target_term);
                enforcement_applied = "post_decode_constraint_injection".to_string();
            }
        }

        let observed = contains_term(&out, &rule.target_term, rule.case_sensitive);
        checks.push(GlossaryViolation {
            rule_id: rule.id.clone(),
            source_term: rule.source_term.clone(),
            expected_target: rule.target_term.clone(),
            observed_in_target: observed,
            enforcement_applied,
        });
    }

    (out, checks)
}

fn contains_term(haystack: &str, needle: &str, case_sensitive: bool) -> bool {
    if case_sensitive {
        haystack.contains(needle)
    } else {
        haystack.to_lowercase().contains(&needle.to_lowercase())
    }
}

fn find_word_boundary_match(text: &str, needle: &str, case_sensitive: bool) -> Option<(usize, usize)> {
    if needle.is_empty() {
        return None;
    }
    if case_sensitive {
        let mut offset = 0;
        while let Some(pos) = text[offset..].find(needle) {
            let start = offset + pos;
            let end = start + needle.len();
            if boundaries_ok(text, start, end) {
                return Some((start, end));
            }
            offset = start + needle.chars().next()?.len_utf8();
        }
    } else {
        let lower_text = text.to_lowercase();
        let lower_needle = needle.to_lowercase();
        if lower_text.len() == text.len() {
            let mut offset = 0;
            while let Some(pos) = lower_text[offset..].find(&lower_needle) {
                let start = offset + pos;
                let end = start + lower_needle.len();
                if boundaries_ok(text, start, end) {
                    return Some((start, end));
                }
                offset = start + 1;
            }
        } else if let Some(pos) = lower_text.find(&lower_needle) {
            return Some((pos, (pos + lower_needle.len()).min(text.len())));
        }
    }
    None
}

fn boundaries_ok(text: &str, start: usize, end: usize) -> bool {
    let left_ok = if start == 0 {
        true
    } else {
        text[..start]
            .chars()
            .next_back()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true)
    };
    let right_ok = if end >= text.len() {
        true
    } else {
        text[end..]
            .chars()
            .next()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true)
    };
    left_ok && right_ok
}
