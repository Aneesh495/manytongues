//! Cross-script currency symbol, percentage sign, email/URL literal, and ISO-8601 date
//! preservation verifier across rendered multilingual target strings without regex overhead.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityParityReport {
    pub expected_entities: Vec<String>,
    pub preserved_entities: Vec<String>,
    pub missing_entities: Vec<String>,
    pub parity_rate: f64,
    pub all_preserved: bool,
}

fn trim_trailing_punct(tok: &str) -> &str {
    tok.trim_start_matches(['(', '[', '{', '"', '\'', '«'])
        .trim_end_matches([',', '.', ';', ':', '!', '?', ')', ']', '}', '"', '\'', '»', '।', '؟'])
}

fn is_iso_date(tok: &str) -> bool {
    let b = tok.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[0..4].iter().all(|c| c.is_ascii_digit())
        && b[5..7].iter().all(|c| c.is_ascii_digit())
        && b[8..10].iter().all(|c| c.is_ascii_digit())
}

fn is_protected_entity_token(tok: &str) -> bool {
    if tok.is_empty() {
        return false;
    }
    if tok.starts_with("http://") || tok.starts_with("https://") {
        return true;
    }
    if tok.contains('@') && tok.contains('.') && !tok.starts_with('@') && !tok.ends_with('@') {
        return true;
    }
    if is_iso_date(tok) {
        return true;
    }
    if tok.ends_with('%') && tok.chars().any(|c| c.is_ascii_digit()) {
        return true;
    }
    let first = tok.chars().next().unwrap_or(' ');
    if matches!(first, '€' | '$' | '£' | '¥') && tok.chars().any(|c| c.is_ascii_digit()) {
        return true;
    }
    false
}

/// Checks whether every currency amount, percentage, ISO-8601 date, URL, and email address
/// found in `source` survives intact into `target` after digit localization folding.
pub fn audit_numeric_and_currency_parity(source: &str, target: &str) -> EntityParityReport {
    let norm_src = crate::placeholders::normalize_numeral_digits(source);
    let norm_tgt = crate::placeholders::normalize_numeral_digits(target);

    let expected_entities: Vec<String> = norm_src
        .split_whitespace()
        .map(trim_trailing_punct)
        .filter(|t| is_protected_entity_token(t))
        .map(|s| s.to_string())
        .collect();

    let mut preserved_entities = Vec::new();
    let mut missing_entities = Vec::new();

    for ent in &expected_entities {
        let compact_ent = ent.replace(' ', "");
        let compact_tgt = norm_tgt.replace(' ', "");
        if norm_tgt.contains(ent.as_str()) || compact_tgt.contains(&compact_ent) {
            preserved_entities.push(ent.clone());
        } else {
            missing_entities.push(ent.clone());
        }
    }

    let parity_rate = if expected_entities.is_empty() {
        1.0
    } else {
        preserved_entities.len() as f64 / expected_entities.len() as f64
    };

    EntityParityReport {
        expected_entities,
        preserved_entities,
        missing_entities: missing_entities.clone(),
        parity_rate,
        all_preserved: missing_entities.is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_currency_percentage_email_and_date_parity() {
        let src = "Contact ops@novacore.io before 2026-12-31 for €490 tier (34.5% savings).";
        let good = "Contactez ops@novacore.io avant 2026-12-31 pour €490 (34.5% économie).";
        let r_good = audit_numeric_and_currency_parity(src, good);
        assert!(r_good.all_preserved);
        assert_eq!(r_good.expected_entities.len(), 4);

        let bad = "Contactez support avant demain.";
        let r_bad = audit_numeric_and_currency_parity(src, bad);
        assert!(!r_bad.all_preserved);
        assert_eq!(r_bad.missing_entities.len(), 4);
    }
}
