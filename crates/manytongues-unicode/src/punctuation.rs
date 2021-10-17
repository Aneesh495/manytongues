//! Script-aware typographic punctuation localization and spacing rules
//! (French guillemets, German low-high quotes, Spanish inverted marks, Arabic/Devanagari punctuation).

use manytongues_spec::LanguageId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PunctuationPolicy {
    PreserveRaw,
    LocalizeTargetTypographic,
}

/// Applies language-specific typographic punctuation rules without altering protected placeholders.
pub fn localize_punctuation(
    text: &str,
    target_lang: &LanguageId,
    policy: PunctuationPolicy,
) -> String {
    if policy == PunctuationPolicy::PreserveRaw {
        return text.to_string();
    }

    match target_lang.iso639_3() {
        "fra" => format_french_spacing(text),
        "deu" => format_german_quotes(text),
        "arb" | "pes" | "urd" => format_arabic_punctuation(text),
        "hin" | "mar" => format_devanagari_danda(text),
        "spa" => format_spanish_clauses(text),
        _ => text.to_string(),
    }
}

fn format_french_spacing(text: &str) -> String {
    let mut out = text.replace("« ", "«\u{00A0}").replace(" »", "\u{00A0}»");
    for mark in [':', ';', '!', '?'] {
        let bare = format!("{mark}");
        let spaced = format!("\u{202F}{mark}");
        // Only insert narrow non-breaking space when preceded by an alphanumeric word char
        let mut rebuilt = String::with_capacity(out.len() + 8);
        let chars: Vec<char> = out.chars().collect();
        for (i, &ch) in chars.iter().enumerate() {
            if ch == mark && i > 0 && chars[i - 1].is_alphanumeric() {
                // Skip URLs (`https://`) and placeholders (`⟦NUM:0⟧`)
                let prev_slice: String = chars[i.saturating_sub(6)..i].iter().collect();
                if prev_slice.ends_with("http") || prev_slice.ends_with("https") || prev_slice.contains('⟦') {
                    rebuilt.push(ch);
                } else {
                    rebuilt.push_str(&spaced);
                }
            } else {
                rebuilt.push(ch);
            }
        }
        let _ = bare;
        out = rebuilt;
    }
    out
}

fn format_german_quotes(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 4);
    let mut opening = true;
    for ch in text.chars() {
        if ch == '"' {
            out.push(if opening { '„' } else { '“' });
            opening = !opening;
        } else {
            out.push(ch);
        }
    }
    out
}

fn format_arabic_punctuation(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 4);
    let chars: Vec<char> = text.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        match ch {
            ',' => {
                // Keep ASCII comma inside numbers (`1,000`)
                let is_num_sep = i > 0
                    && i + 1 < chars.len()
                    && chars[i - 1].is_ascii_digit()
                    && chars[i + 1].is_ascii_digit();
                out.push(if is_num_sep { ',' } else { '،' });
            }
            ';' => out.push('؛'),
            '?' => out.push('؟'),
            _ => out.push(ch),
        }
    }
    out
}

fn format_devanagari_danda(text: &str) -> String {
    let trimmed = text.trim_end();
    if let Some(prefix) = trimmed.strip_suffix('.') {
        // Avoid altering decimal numbers or abbreviations ending in digit + dot
        if prefix.chars().last().map(|c| !c.is_ascii_digit()).unwrap_or(false) {
            return format!("{prefix}।");
        }
    }
    text.to_string()
}

fn format_spanish_clauses(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.ends_with('?') && !trimmed.starts_with('¿') {
        return format!("¿{trimmed}");
    }
    if trimmed.ends_with('!') && !trimmed.starts_with('¡') {
        return format!("¡{trimmed}");
    }
    text.to_string()
}
