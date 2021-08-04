//! Bilingual error taxonomy covering false friends, numbers, named entities,
//! idioms, contextual agreement, code-switch spans, long context, and unseen scripts.

use manytongues_spec::{LanguageId, ScriptCode};
use manytongues_unicode::{
    placeholders::{extract_placeholders, normalize_numeral_digits},
    profile_scripts,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorMode {
    FalseFriend,
    NumberMismatch,
    NamedEntityDrift,
    IdiomLiteralism,
    ContextualAgreement,
    CodeSwitchFailure,
    LongContextDrop,
    UnseenScriptFallback,
    LiteralVsNatural,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErrorAuditRecord {
    pub source_lang: LanguageId,
    pub target_lang: LanguageId,
    pub modes: Vec<ErrorMode>,
    pub notes: Vec<String>,
}

const KNOWN_FALSE_FRIEND_PAIRS: &[(&str, &str)] = &[
    ("actually", "actualmente"),
    ("embarrassed", "embarazada"),
    ("library", "libreria"),
    ("sensible", "sensible"),
    ("attend", "atender"),
    ("gift", "gift"),
    ("bekommen", "become"),
];

/// Classifies likely bilingual failure modes between source, hypothesis, and reference.
pub fn classify_error_modes(
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
    source: &str,
    hypothesis: &str,
    reference: &str,
    chrf_score: f64,
    protected_brands: &[String],
) -> ErrorAuditRecord {
    let mut modes = Vec::new();
    let mut notes = Vec::new();

    // 1. Number mismatch check
    let src_ph = extract_placeholders(source, src_lang.script(), protected_brands);
    let norm_hyp = normalize_numeral_digits(hypothesis);
    for rec in &src_ph.map.records {
        if !norm_hyp.contains(&rec.normalized_value) && !hypothesis.contains(&rec.original_surface)
        {
            if matches!(rec.kind, manytongues_spec::PlaceholderKind::BrandName) {
                if !modes.contains(&ErrorMode::NamedEntityDrift) {
                    modes.push(ErrorMode::NamedEntityDrift);
                    notes.push(format!("Missing brand/entity '{}'", rec.original_surface));
                }
            } else if !modes.contains(&ErrorMode::NumberMismatch) {
                modes.push(ErrorMode::NumberMismatch);
                notes.push(format!("Missing numeric value '{}'", rec.original_surface));
            }
        }
    }

    // 2. False friend lexical trap check
    let s_low = source.to_lowercase();
    let h_low = hypothesis.to_lowercase();
    let r_low = reference.to_lowercase();
    for &(src_w, trap_w) in KNOWN_FALSE_FRIEND_PAIRS {
        if s_low.contains(src_w) && h_low.contains(trap_w) && !r_low.contains(trap_w) {
            modes.push(ErrorMode::FalseFriend);
            notes.push(format!("False friend '{src_w}' -> '{trap_w}'"));
            break;
        }
    }

    // 3. Code-switch failure check
    let sp = profile_scripts(source);
    if sp.has_code_switch && chrf_score < 40.0 {
        modes.push(ErrorMode::CodeSwitchFailure);
        notes.push("Multi-script code-switch segment degraded below chrF 40".to_string());
    }

    // 4. Unseen script check
    if !tgt_lang.script().is_launch_supported()
        || tgt_lang.script() == ScriptCode::Beng
        || !src_lang.script().is_launch_supported()
    {
        modes.push(ErrorMode::UnseenScriptFallback);
        notes.push("Pair includes unseen/unvalidated writing system".to_string());
    }

    // 5. Long context truncation / drop
    let src_words = source.split_whitespace().count();
    let hyp_words = hypothesis.split_whitespace().count();
    if src_words >= 30 && hyp_words * 2 < src_words {
        modes.push(ErrorMode::LongContextDrop);
        notes.push(format!("Long input ({src_words}w) truncated to {hyp_words}w"));
    }

    // 6. Literal vs natural gap when structure mirrors source length tightly but chrF is moderate
    if (35.0..65.0).contains(&chrf_score) && modes.is_empty() {
        modes.push(ErrorMode::LiteralVsNatural);
        notes.push("Acceptable lexical transfer with literal phrasing divergence".to_string());
    }

    ErrorAuditRecord {
        source_lang: src_lang.clone(),
        target_lang: tgt_lang.clone(),
        modes,
        notes,
    }
}
