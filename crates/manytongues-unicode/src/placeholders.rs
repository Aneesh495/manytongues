//! Reversible placeholder extraction, restoration, and exact preservation verification
//! for numbers, quantities, currencies, URLs, emails, code identifiers, and brand names.

use std::collections::{BTreeMap, HashMap};

use manytongues_spec::{PlaceholderKind, PlaceholderRecord, ScriptCode, SpanKind};
use serde::{Deserialize, Serialize};

use crate::script::segment_code_switch;

/// Reversible mapping table between injected placeholder tokens and original surfaces.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlaceholderMap {
    pub records: Vec<PlaceholderRecord>,
    pub token_to_surface: BTreeMap<String, String>,
}

/// Result of extracting reversible placeholders from a source segment.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionOutput {
    pub masked_text: String,
    pub map: PlaceholderMap,
}

/// Integrity verification summary after rehydrating placeholders in translated output.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlaceholderIntegrityReport {
    pub expected_count: usize,
    pub preserved_count: usize,
    pub missing_tokens: Vec<String>,
    pub duplicated_tokens: Vec<String>,
    pub all_preserved: bool,
}

/// Normalizes script-specific numerals (Arabic-Indic / Devanagari) to ASCII digits for invariant checks.
pub fn normalize_numeral_digits(surface: &str) -> String {
    surface
        .chars()
        .map(|ch| match ch {
            '\u{0660}'..='\u{0669}' => char::from_u32('0' as u32 + (ch as u32 - 0x0660)).unwrap(),
            '\u{06F0}'..='\u{06F9}' => char::from_u32('0' as u32 + (ch as u32 - 0x06F0)).unwrap(),
            '\u{0966}'..='\u{096F}' => char::from_u32('0' as u32 + (ch as u32 - 0x0966)).unwrap(),
            _ => ch,
        })
        .collect()
}

/// Extracts reversible placeholders from source text while preserving span boundaries.
pub fn extract_placeholders(
    text: &str,
    primary_script: ScriptCode,
    protected_brands: &[String],
) -> ExtractionOutput {
    let spans = segment_code_switch(text, primary_script, protected_brands);
    let mut masked = String::with_capacity(text.len());
    let mut records = Vec::new();
    let mut token_to_surface = BTreeMap::new();
    let mut cursor = 0usize;
    let mut counter = 0usize;

    for span in spans {
        if span.start_byte > cursor {
            masked.push_str(&text[cursor..span.start_byte]);
        }

        let placeholder_kind = match span.kind {
            SpanKind::NumericQuantity => Some(PlaceholderKind::Number),
            SpanKind::CurrencyUnit => Some(PlaceholderKind::QuantityUnit),
            SpanKind::ProtectedBrand => Some(PlaceholderKind::BrandName),
            SpanKind::UrlOrEmail => {
                if span.text.contains("://") {
                    Some(PlaceholderKind::Url)
                } else {
                    Some(PlaceholderKind::Email)
                }
            }
            SpanKind::CodeIdentifier => Some(PlaceholderKind::CodeToken),
            _ => None,
        };

        if let Some(kind) = placeholder_kind {
            let prefix = match kind {
                PlaceholderKind::Number => "NUM",
                PlaceholderKind::QuantityUnit => "UNIT",
                PlaceholderKind::BrandName => "BRAND",
                PlaceholderKind::Url => "URL",
                PlaceholderKind::Email => "EMAIL",
                PlaceholderKind::CodeToken => "CODE",
                PlaceholderKind::GlossaryTerm => "TERM",
            };
            let token = format!("⟦{prefix}:{counter}⟧");
            counter += 1;
            let norm_val = normalize_numeral_digits(&span.text);
            token_to_surface.insert(token.clone(), span.text.clone());
            records.push(PlaceholderRecord {
                token: token.clone(),
                kind,
                original_surface: span.text.clone(),
                normalized_value: norm_val,
                preserved_in_target: false,
            });
            masked.push_str(&token);
        } else {
            masked.push_str(&span.text);
        }
        cursor = span.end_byte;
    }

    if cursor < text.len() {
        masked.push_str(&text[cursor..]);
    }

    ExtractionOutput {
        masked_text: masked,
        map: PlaceholderMap {
            records,
            token_to_surface,
        },
    }
}

/// Restores extracted placeholder tokens in the translated target text and checks integrity.
pub fn rehydrate_placeholders(
    decoded: &str,
    map: &mut PlaceholderMap,
) -> (String, PlaceholderIntegrityReport) {
    let mut restored = decoded.to_string();
    let mut counts: HashMap<String, usize> = HashMap::new();

    for rec in &mut map.records {
        let count = restored.matches(&rec.token).count();
        counts.insert(rec.token.clone(), count);
        if count >= 1 {
            rec.preserved_in_target = true;
            restored = restored.replace(&rec.token, &rec.original_surface);
        } else if restored.contains(&rec.original_surface)
            || (!rec.normalized_value.is_empty()
                && normalize_numeral_digits(&restored).contains(&rec.normalized_value))
        {
            // Model emitted the literal surface directly instead of the placeholder token
            rec.preserved_in_target = true;
        } else {
            rec.preserved_in_target = false;
        }
    }

    let report = verify_placeholder_integrity(map, &counts);
    (restored, report)
}

/// Summarizes missing or duplicated placeholder tokens without mutating text.
pub fn verify_placeholder_integrity(
    map: &PlaceholderMap,
    observed_token_counts: &HashMap<String, usize>,
) -> PlaceholderIntegrityReport {
    let mut missing_tokens = Vec::new();
    let mut duplicated_tokens = Vec::new();
    let mut preserved_count = 0usize;

    for rec in &map.records {
        let c = observed_token_counts.get(&rec.token).copied().unwrap_or(0);
        if c > 1 {
            duplicated_tokens.push(rec.token.clone());
        }
        if rec.preserved_in_target {
            preserved_count += 1;
        } else {
            missing_tokens.push(rec.token.clone());
        }
    }

    PlaceholderIntegrityReport {
        expected_count: map.records.len(),
        preserved_count,
        all_preserved: missing_tokens.is_empty() && duplicated_tokens.is_empty(),
        missing_tokens,
        duplicated_tokens,
    }
}
