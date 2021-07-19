//! Script classification, script distribution profiling, code-switch span segmentation,
//! and sentence boundary detection across multi-script inputs.

use std::collections::BTreeMap;

use manytongues_spec::{LanguageId, ScriptCode, SegmentSpan, SpanKind};
use serde::{Deserialize, Serialize};

/// Summary of Unicode script distribution across an input text.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptProfileSummary {
    pub dominant_script: ScriptCode,
    pub total_letters: usize,
    pub counts: BTreeMap<ScriptCode, usize>,
    pub has_code_switch: bool,
    pub has_rtl: bool,
}

/// Maps any Unicode scalar value to its ManyTongues ISO 15924 script category.
pub fn classify_char_script(ch: char) -> ScriptCode {
    let cp = ch as u32;
    match cp {
        0x0041..=0x005A
        | 0x0061..=0x007A
        | 0x00C0..=0x024F
        | 0x1E00..=0x1EFF => ScriptCode::Latn,
        0x0370..=0x03FF | 0x1F00..=0x1FFF => ScriptCode::Grek,
        0x0400..=0x052F | 0x2DE0..=0x2DFF | 0xA640..=0xA69F => ScriptCode::Cyrl,
        0x0590..=0x05FF => ScriptCode::Hebr,
        0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF => {
            ScriptCode::Arab
        }
        0x0900..=0x097F | 0xA8E0..=0xA8FF => ScriptCode::Deva,
        0x0980..=0x09FF => ScriptCode::Beng,
        0x3040..=0x309F => ScriptCode::Hira,
        0x30A0..=0x30FF => ScriptCode::Kana,
        0x4E00..=0x9FFF | 0x3400..=0x4DBF => ScriptCode::Hani,
        0xAC00..=0xD7AF | 0x1100..=0x11FF => ScriptCode::Hang,
        _ => ScriptCode::Unknown,
    }
}

/// Profiles script counts and detects whether multiple non-trivial writing systems co-occur.
pub fn profile_scripts(text: &str) -> ScriptProfileSummary {
    let mut counts: BTreeMap<ScriptCode, usize> = BTreeMap::new();
    let mut total_letters = 0usize;
    let mut has_rtl = false;

    for ch in text.chars() {
        let sc = classify_char_script(ch);
        if sc != ScriptCode::Unknown {
            *counts.entry(sc).or_insert(0) += 1;
            total_letters += 1;
            if matches!(sc, ScriptCode::Arab | ScriptCode::Hebr) {
                has_rtl = true;
            }
        }
    }

    let dominant_script = counts
        .iter()
        .max_by_key(|(_, c)| *c)
        .map(|(s, _)| *s)
        .unwrap_or(ScriptCode::Unknown);

    let significant_scripts = counts
        .values()
        .filter(|&&c| c >= 2 || (total_letters > 0 && c * 10 >= total_letters))
        .count();

    ScriptProfileSummary {
        dominant_script,
        total_letters,
        counts,
        has_code_switch: significant_scripts > 1,
        has_rtl,
    }
}

/// Segments text into typed reversible spans separating native text, code-switched foreign
/// runs, numeric quantities, protected brands, URLs, and code identifiers.
pub fn segment_code_switch(
    text: &str,
    primary_script: ScriptCode,
    protected_brands: &[String],
) -> Vec<SegmentSpan> {
    let mut spans = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;

    while i < bytes.len() {
        // 1. Protected brand exact match
        if let Some(brand) = match_brand_at(text, i, protected_brands) {
            let end = i + brand.len();
            spans.push(SegmentSpan {
                start_byte: i,
                end_byte: end,
                text: brand.to_string(),
                kind: SpanKind::ProtectedBrand,
                script: infer_dominant_script(brand),
                language_hint: None,
                placeholder_id: None,
            });
            i = end;
            continue;
        }

        let rest = &text[i..];

        // 2. URL match
        if rest.starts_with("http://") || rest.starts_with("https://") {
            let len = rest
                .find(|c: char| c.is_whitespace() || matches!(c, ')' | ']' | '>' | '"' | '\''))
                .unwrap_or(rest.len());
            spans.push(SegmentSpan {
                start_byte: i,
                end_byte: i + len,
                text: rest[..len].to_string(),
                kind: SpanKind::UrlOrEmail,
                script: ScriptCode::Latn,
                language_hint: None,
                placeholder_id: None,
            });
            i += len;
            continue;
        }

        // 3. Inline backtick code token
        if rest.starts_with('`') {
            if let Some(close) = rest[1..].find('`') {
                let len = close + 2;
                spans.push(SegmentSpan {
                    start_byte: i,
                    end_byte: i + len,
                    text: rest[..len].to_string(),
                    kind: SpanKind::CodeIdentifier,
                    script: ScriptCode::Latn,
                    language_hint: None,
                    placeholder_id: None,
                });
                i += len;
                continue;
            }
        }

        let ch = rest.chars().next().unwrap();
        // 4. Whitespace or punctuation
        if ch.is_whitespace() || is_boundary_punct(ch) {
            let len = ch.len_utf8();
            spans.push(SegmentSpan {
                start_byte: i,
                end_byte: i + len,
                text: ch.to_string(),
                kind: SpanKind::Punctuation,
                script: ScriptCode::Unknown,
                language_hint: None,
                placeholder_id: None,
            });
            i += len;
            continue;
        }

        // 5. Numeric quantity (ASCII, Arabic-Indic, Extended Arabic-Indic, Devanagari digits)
        if is_numeric_start(rest) {
            let len = scan_numeric_quantity(rest);
            let slice = &rest[..len];
            let kind = if slice.chars().any(|c| matches!(c, '$' | '€' | '£' | '¥' | '₹' | '₽' | '%'))
            {
                SpanKind::CurrencyUnit
            } else {
                SpanKind::NumericQuantity
            };
            spans.push(SegmentSpan {
                start_byte: i,
                end_byte: i + len,
                text: slice.to_string(),
                kind,
                script: ScriptCode::Unknown,
                language_hint: None,
                placeholder_id: None,
            });
            i += len;
            continue;
        }

        // 6. Contiguous script-homogeneous word/phrase run
        let run_script = classify_char_script(ch);
        let mut end = i + ch.len_utf8();
        while end < text.len() {
            if match_brand_at(text, end, protected_brands).is_some() {
                break;
            }
            let next_ch = text[end..].chars().next().unwrap();
            if next_ch.is_whitespace() || is_boundary_punct(next_ch) || next_ch == '`' {
                break;
            }
            let next_sc = classify_char_script(next_ch);
            if run_script != ScriptCode::Unknown
                && next_sc != ScriptCode::Unknown
                && next_sc != run_script
            {
                break;
            }
            end += next_ch.len_utf8();
        }

        let token = &text[i..end];
        let kind = if is_email_like(token) {
            SpanKind::UrlOrEmail
        } else if is_snake_or_camel_code(token) {
            SpanKind::CodeIdentifier
        } else if primary_script != ScriptCode::Unknown
            && run_script != ScriptCode::Unknown
            && run_script != primary_script
        {
            SpanKind::CodeSwitchForeign
        } else {
            SpanKind::NativeText
        };

        let lang_hint = infer_language_hint(run_script);
        spans.push(SegmentSpan {
            start_byte: i,
            end_byte: end,
            text: token.to_string(),
            kind,
            script: run_script,
            language_hint: lang_hint,
            placeholder_id: None,
        });
        i = end;
    }

    merge_adjacent_spans(spans)
}

fn match_brand_at<'a>(text: &str, idx: usize, brands: &'a [String]) -> Option<&'a str> {
    if idx > 0 {
        let prev = text[..idx].chars().next_back()?;
        if prev.is_alphanumeric() {
            return None;
        }
    }
    let rest = &text[idx..];
    let mut best: Option<&str> = None;
    for brand in brands {
        if brand.is_empty() || !rest.starts_with(brand.as_str()) {
            continue;
        }
        let after = &rest[brand.len()..];
        let boundary_ok = after
            .chars()
            .next()
            .map(|c| !c.is_alphanumeric())
            .unwrap_or(true);
        if boundary_ok && best.map(|b| brand.len() > b.len()).unwrap_or(true) {
            best = Some(brand.as_str());
        }
    }
    best
}

fn infer_dominant_script(s: &str) -> ScriptCode {
    profile_scripts(s).dominant_script
}

fn infer_language_hint(script: ScriptCode) -> Option<LanguageId> {
    match script {
        ScriptCode::Deva => Some(LanguageId("hin_Deva".to_string())),
        ScriptCode::Grek => Some(LanguageId("ell_Grek".to_string())),
        ScriptCode::Arab => Some(LanguageId("arb_Arab".to_string())),
        ScriptCode::Cyrl => Some(LanguageId("rus_Cyrl".to_string())),
        _ => None,
    }
}

fn is_boundary_punct(ch: char) -> bool {
    matches!(
        ch,
        ',' | ';' | ':' | '!' | '?' | '(' | ')' | '[' | ']' | '{' | '}' | '"' | '«' | '»' | '،'
            | '؛' | '؟' | '।' | '॥'
    )
}

fn is_script_digit(ch: char) -> bool {
    ch.is_ascii_digit()
        || ('\u{0660}'..='\u{0669}').contains(&ch)
        || ('\u{06F0}'..='\u{06F9}').contains(&ch)
        || ('\u{0966}'..='\u{096F}').contains(&ch)
}

fn is_numeric_start(rest: &str) -> bool {
    let mut chars = rest.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if is_script_digit(first) {
        return true;
    }
    if matches!(first, '+' | '-' | '$' | '€' | '£' | '¥' | '₹' | '₽') {
        return chars.next().map(is_script_digit).unwrap_or(false);
    }
    false
}

fn scan_numeric_quantity(rest: &str) -> usize {
    let mut len = 0usize;
    let mut chars = rest.char_indices().peekable();
    while let Some((idx, ch)) = chars.next() {
        let valid = is_script_digit(ch)
            || matches!(ch, '.' | ',' | ':' | '/' | '-' | '+' | '%' | '$' | '€' | '£' | '¥' | '₹' | '₽');
        if !valid {
            break;
        }
        // Avoid trailing sentence period
        if ch == '.' && chars.peek().map(|(_, n)| !is_script_digit(*n)).unwrap_or(true) {
            break;
        }
        len = idx + ch.len_utf8();
    }
    len.max(rest.chars().next().map(|c| c.len_utf8()).unwrap_or(0))
}

fn is_email_like(token: &str) -> bool {
    let Some((user, host)) = token.split_once('@') else {
        return false;
    };
    !user.is_empty() && host.contains('.') && !host.ends_with('.')
}

fn is_snake_or_camel_code(token: &str) -> bool {
    if token.contains('_') && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return true;
    }
    let has_lower = token.chars().any(|c| c.is_ascii_lowercase());
    let upper_mid = token
        .chars()
        .skip(1)
        .any(|c| c.is_ascii_uppercase());
    has_lower && upper_mid && token.chars().all(|c| c.is_ascii_alphanumeric())
}

fn merge_adjacent_spans(spans: Vec<SegmentSpan>) -> Vec<SegmentSpan> {
    let mut merged: Vec<SegmentSpan> = Vec::with_capacity(spans.len());
    for span in spans {
        if let Some(prev) = merged.last_mut() {
            let can_merge = prev.kind == span.kind
                && matches!(prev.kind, SpanKind::NativeText | SpanKind::CodeSwitchForeign)
                && prev.script == span.script
                && prev.end_byte == span.start_byte;
            if can_merge {
                prev.end_byte = span.end_byte;
                prev.text.push_str(&span.text);
                continue;
            }
        }
        merged.push(span);
    }
    merged
}

/// Splits document text into sentence segments while respecting abbreviations, decimals,
/// URLs, and multi-script sentence terminators (`.`, `!`, `?`, `؟`, `।`, `॥`, newlines).
pub fn split_sentences(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut start = 0usize;
    let chars: Vec<(usize, char)> = text.char_indices().collect();

    for (pos, &(byte_idx, ch)) in chars.iter().enumerate() {
        if ch == '\n' {
            let seg = text[start..byte_idx].trim();
            if !seg.is_empty() {
                sentences.push(seg.to_string());
            }
            start = byte_idx + ch.len_utf8();
            continue;
        }

        let is_term = matches!(ch, '.' | '!' | '?' | '؟' | '।' | '॥' | '。');
        if !is_term {
            continue;
        }

        // Guard decimal numbers (e.g. 3.14) and URLs
        if ch == '.' {
            let prev_digit = pos > 0 && is_script_digit(chars[pos - 1].1);
            let next_digit = pos + 1 < chars.len() && is_script_digit(chars[pos + 1].1);
            if prev_digit && next_digit {
                continue;
            }
            let slice_before = &text[start..byte_idx];
            if slice_before.ends_with("v1")
                || slice_before.ends_with("v2")
                || slice_before.ends_with("e.g")
                || slice_before.ends_with("i.e")
                || slice_before.ends_with("Dr")
                || slice_before.ends_with("Mr")
                || slice_before.ends_with("Ms")
            {
                continue;
            }
            if pos + 1 < chars.len() && !chars[pos + 1].1.is_whitespace() {
                continue;
            }
        }

        let end = byte_idx + ch.len_utf8();
        let seg = text[start..end].trim();
        if !seg.is_empty() {
            sentences.push(seg.to_string());
        }
        start = end;
    }

    let tail = text[start..].trim();
    if !tail.is_empty() {
        sentences.push(tail.to_string());
    }
    sentences
}
