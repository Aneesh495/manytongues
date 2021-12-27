//! Detailed orthographic, punctuation, clitic, and numeral profiles for all
//! 14 launch languages and 3 reserved unseen writing-system trajectories.

use manytongues_spec::{LanguageId, ScriptCode};
use serde::{Deserialize, Serialize};

/// Typography, quoting, clitic, and numeral conventions for a single language+script.
#[derive(Debug, Clone, Serialize)]
pub struct OrthographicProfile {
    pub language: LanguageId,
    pub script: ScriptCode,
    pub primary_open_quote: &'static str,
    pub primary_close_quote: &'static str,
    pub secondary_open_quote: &'static str,
    pub secondary_close_quote: &'static str,
    pub decimal_separator: char,
    pub thousands_separator: &'static str,
    pub space_before_double_punct: bool,
    pub inverted_interrogative_exclamative: bool,
    pub sentence_terminators: &'static [&'static str],
    pub clitic_prefixes: &'static [&'static str],
    pub characteristic_diacritics: &'static [char],
    pub native_zero_digit: Option<char>,
    pub right_to_left: bool,
    pub has_case_distinction: bool,
    pub average_word_len_chars: f32,
}

/// Complete registry of orthographic profiles for launch and reserved trajectories.
pub fn orthographic_profile(lang: &LanguageId) -> OrthographicProfile {
    match lang.0.as_str() {
        "eng_Latn" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Latn,
            primary_open_quote: "“",
            primary_close_quote: "”",
            secondary_open_quote: "‘",
            secondary_close_quote: "’",
            decimal_separator: '.',
            thousands_separator: ",",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &[],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 4.8,
        },
        "spa_Latn" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Latn,
            primary_open_quote: "«",
            primary_close_quote: "»",
            secondary_open_quote: "“",
            secondary_close_quote: "”",
            decimal_separator: ',',
            thousands_separator: ".",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: true,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['á', 'é', 'í', 'ó', 'ú', 'ü', 'ñ'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 5.1,
        },
        "fra_Latn" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Latn,
            primary_open_quote: "«\u{00A0}",
            primary_close_quote: "\u{00A0}»",
            secondary_open_quote: "“",
            secondary_close_quote: "”",
            decimal_separator: ',',
            thousands_separator: "\u{202F}",
            space_before_double_punct: true,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &["l'", "d'", "qu'", "j'", "n'", "s'", "c'", "m'", "t'"],
            characteristic_diacritics: &['à', 'â', 'æ', 'ç', 'é', 'è', 'ê', 'ë', 'î', 'ï', 'ô', 'œ', 'ù', 'û', 'ü', 'ÿ'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 5.0,
        },
        "deu_Latn" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Latn,
            primary_open_quote: "„",
            primary_close_quote: "“",
            secondary_open_quote: "‚",
            secondary_close_quote: "‘",
            decimal_separator: ',',
            thousands_separator: ".",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['ä', 'ö', 'ü', 'ß', 'Ä', 'Ö', 'Ü'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 6.2,
        },
        "por_Latn" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Latn,
            primary_open_quote: "«",
            primary_close_quote: "»",
            secondary_open_quote: "“",
            secondary_close_quote: "”",
            decimal_separator: ',',
            thousands_separator: ".",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['á', 'à', 'â', 'ã', 'ç', 'é', 'ê', 'í', 'ó', 'ô', 'õ', 'ú'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 5.2,
        },
        "ita_Latn" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Latn,
            primary_open_quote: "«",
            primary_close_quote: "»",
            secondary_open_quote: "“",
            secondary_close_quote: "”",
            decimal_separator: ',',
            thousands_separator: ".",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &["l'", "un'", "d'", "nell'", "dell'", "all'", "sull'"],
            characteristic_diacritics: &['à', 'è', 'é', 'ì', 'ò', 'ó', 'ù'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 5.3,
        },
        "nld_Latn" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Latn,
            primary_open_quote: "“",
            primary_close_quote: "”",
            secondary_open_quote: "‘",
            secondary_close_quote: "’",
            decimal_separator: ',',
            thousands_separator: ".",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &["'t", "'n", "'s"],
            characteristic_diacritics: &['ë', 'ï', 'é', 'è', 'ä', 'ö', 'ü'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 5.6,
        },
        "pol_Latn" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Latn,
            primary_open_quote: "„",
            primary_close_quote: "”",
            secondary_open_quote: "«",
            secondary_close_quote: "»",
            decimal_separator: ',',
            thousands_separator: " ",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['ą', 'ć', 'ę', 'ł', 'ń', 'ó', 'ś', 'ź', 'ż'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 5.9,
        },
        "tur_Latn" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Latn,
            primary_open_quote: "“",
            primary_close_quote: "”",
            secondary_open_quote: "‘",
            secondary_close_quote: "’",
            decimal_separator: ',',
            thousands_separator: ".",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['ç', 'ğ', 'ı', 'İ', 'ö', 'ş', 'ü'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 6.0,
        },
        "rus_Cyrl" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Cyrl,
            primary_open_quote: "«",
            primary_close_quote: "»",
            secondary_open_quote: "„",
            secondary_close_quote: "“",
            decimal_separator: ',',
            thousands_separator: "\u{00A0}",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['ё', 'Ё', 'й', 'Й'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 6.1,
        },
        "ukr_Cyrl" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Cyrl,
            primary_open_quote: "«",
            primary_close_quote: "»",
            secondary_open_quote: "„",
            secondary_close_quote: "“",
            decimal_separator: ',',
            thousands_separator: "\u{00A0}",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['ґ', 'є', 'і', 'ї', 'Ґ', 'Є', 'І', 'Ї'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 5.9,
        },
        "arb_Arab" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Arab,
            primary_open_quote: "«",
            primary_close_quote: "»",
            secondary_open_quote: "“",
            secondary_close_quote: "”",
            decimal_separator: '٫',
            thousands_separator: "٬",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "؟"],
            clitic_prefixes: &["ال", "و", "ف", "ب", "ل", "ك"],
            characteristic_diacritics: &['\u{064E}', '\u{064F}', '\u{0650}', '\u{0651}', '\u{0652}', 'ة', 'ى', 'أ', 'إ', 'آ'],
            native_zero_digit: Some('\u{0660}'),
            right_to_left: true,
            has_case_distinction: false,
            average_word_len_chars: 4.9,
        },
        "hin_Deva" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Deva,
            primary_open_quote: "“",
            primary_close_quote: "”",
            secondary_open_quote: "‘",
            secondary_close_quote: "’",
            decimal_separator: '.',
            thousands_separator: ",",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &["।", "॥", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['\u{0902}', '\u{0901}', '\u{0903}', '\u{094D}', 'ा', 'ि', 'ी'],
            native_zero_digit: Some('\u{0966}'),
            right_to_left: false,
            has_case_distinction: false,
            average_word_len_chars: 4.7,
        },
        "ell_Grek" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Grek,
            primary_open_quote: "«",
            primary_close_quote: "»",
            secondary_open_quote: "“",
            secondary_close_quote: "”",
            decimal_separator: ',',
            thousands_separator: ".",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", ";"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['ά', 'έ', 'ή', 'ί', 'ό', 'ύ', 'ώ', 'ϊ', 'ϋ', 'ς'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 5.5,
        },
        "urd_Arab" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Arab,
            primary_open_quote: "«",
            primary_close_quote: "»",
            secondary_open_quote: "“",
            secondary_close_quote: "”",
            decimal_separator: '.',
            thousands_separator: ",",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &["۔", "!", "؟"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['ٹ', 'ڈ', 'ڑ', 'ے', 'ں', 'ہ'],
            native_zero_digit: Some('\u{06F0}'),
            right_to_left: true,
            has_case_distinction: false,
            average_word_len_chars: 4.6,
        },
        "bel_Cyrl" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Cyrl,
            primary_open_quote: "«",
            primary_close_quote: "»",
            secondary_open_quote: "„",
            secondary_close_quote: "“",
            decimal_separator: ',',
            thousands_separator: " ",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['ў', 'Ў', 'і', 'І'],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 5.8,
        },
        "ben_Beng" => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Beng,
            primary_open_quote: "“",
            primary_close_quote: "”",
            secondary_open_quote: "‘",
            secondary_close_quote: "’",
            decimal_separator: '.',
            thousands_separator: ",",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &["।", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &['\u{0982}', '\u{0981}', '\u{09CD}', 'া', 'ি', 'ী'],
            native_zero_digit: Some('\u{09E6}'),
            right_to_left: false,
            has_case_distinction: false,
            average_word_len_chars: 4.9,
        },
        _ => OrthographicProfile {
            language: lang.clone(),
            script: ScriptCode::Unknown,
            primary_open_quote: "\"",
            primary_close_quote: "\"",
            secondary_open_quote: "'",
            secondary_close_quote: "'",
            decimal_separator: '.',
            thousands_separator: ",",
            space_before_double_punct: false,
            inverted_interrogative_exclamative: false,
            sentence_terminators: &[".", "!", "?"],
            clitic_prefixes: &[],
            characteristic_diacritics: &[],
            native_zero_digit: None,
            right_to_left: false,
            has_case_distinction: true,
            average_word_len_chars: 5.0,
        },
    }
}

/// Checks whether a candidate text contains characteristic diacritics/script forms
/// expected for `lang`, returning a structured diagnostic summary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrthographicComplianceReport {
    pub language: LanguageId,
    pub total_chars: usize,
    pub matching_script_chars: usize,
    pub foreign_script_chars: usize,
    pub script_purity: f32,
    pub terminator_valid: bool,
    pub quote_balance_ok: bool,
    pub bidi_isolation_needed: bool,
    pub issues: Vec<String>,
}

/// Audits rendered translation text against `lang`'s `OrthographicProfile`.
pub fn audit_orthographic_compliance(text: &str, lang: &LanguageId) -> OrthographicComplianceReport {
    let prof = orthographic_profile(lang);
    let mut total_chars = 0usize;
    let mut matching_script_chars = 0usize;
    let mut foreign_script_chars = 0usize;
    let mut open_quotes = 0usize;
    let mut close_quotes = 0usize;
    let mut issues = Vec::new();

    for ch in text.chars() {
        if ch.is_alphabetic() {
            total_chars += 1;
            let detected = crate::script::classify_char_script(ch);
            if detected == prof.script || detected == ScriptCode::Unknown {
                matching_script_chars += 1;
            } else {
                foreign_script_chars += 1;
            }
        }
        let s = ch.to_string();
        if s == prof.primary_open_quote.trim() {
            open_quotes += 1;
        } else if s == prof.primary_close_quote.trim() {
            close_quotes += 1;
        }
    }

    let script_purity = if total_chars == 0 {
        1.0
    } else {
        matching_script_chars as f32 / total_chars as f32
    };

    let trimmed = text.trim();
    let terminator_valid = if trimmed.is_empty() {
        true
    } else {
        let last_ch = trimmed.chars().last().unwrap_or('.');
        if last_ch.is_alphanumeric() {
            true
        } else {
            prof.sentence_terminators
                .iter()
                .any(|t| trimmed.ends_with(t))
                || matches!(last_ch, '»' | '"' | '”' | ')' | ']')
        }
    };
    if !terminator_valid {
        issues.push(format!(
            "Sentence terminator does not match {:?} conventions ({:?})",
            lang.0, prof.sentence_terminators
        ));
    }

    let quote_balance_ok = if prof.primary_open_quote.trim() != prof.primary_close_quote.trim() {
        open_quotes == close_quotes
    } else {
        open_quotes % 2 == 0
    };
    if !quote_balance_ok {
        issues.push(format!(
            "Unbalanced primary quotation marks: {open_quotes} open vs {close_quotes} close"
        ));
    }

    let bidi_isolation_needed = prof.right_to_left && foreign_script_chars > 0;
    if foreign_script_chars > 0 && !prof.right_to_left {
        issues.push(format!(
            "Detected {foreign_script_chars} non-{:?} alphabetic characters",
            prof.script
        ));
    }

    OrthographicComplianceReport {
        language: lang.clone(),
        total_chars,
        matching_script_chars,
        foreign_script_chars,
        script_purity,
        terminator_valid,
        quote_balance_ok,
        bidi_isolation_needed,
        issues,
    }
}

/// Converts Western ASCII digits in `text` to/from target native digits according to profile.
pub fn normalize_language_numerals(text: &str, lang: &LanguageId, to_native: bool) -> String {
    let prof = orthographic_profile(lang);
    let ascii = crate::placeholders::normalize_numeral_digits(text);
    if !to_native {
        return ascii;
    }
    let Some(zero) = prof.native_zero_digit else {
        return ascii;
    };
    let zero_u32 = zero as u32;
    ascii
        .chars()
        .map(|c| {
            if c.is_ascii_digit() {
                let d = c as u32 - ('0' as u32);
                char::from_u32(zero_u32 + d).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_cover_all_launch_and_unseen_languages() {
        let codes = [
            "eng_Latn", "spa_Latn", "fra_Latn", "deu_Latn", "por_Latn", "ita_Latn", "nld_Latn",
            "pol_Latn", "tur_Latn", "rus_Cyrl", "ukr_Cyrl", "arb_Arab", "hin_Deva", "ell_Grek",
            "urd_Arab", "bel_Cyrl", "ben_Beng",
        ];
        for c in codes {
            let lid = LanguageId::parse(c).unwrap();
            let prof = orthographic_profile(&lid);
            assert_ne!(prof.script, ScriptCode::Unknown, "missing profile for {c}");
        }
    }

    #[test]
    fn compliance_audit_and_native_numeral_roundtrip() {
        let arb = LanguageId::parse("arb_Arab").unwrap();
        let native = normalize_language_numerals("latency 42%", &arb, true);
        assert!(native.contains("٤٢"));
        assert_eq!(normalize_language_numerals(&native, &arb, false), "latency 42%");

        let fra = LanguageId::parse("fra_Latn").unwrap();
        let rep = audit_orthographic_compliance("« Bonjour monde ».", &fra);
        assert!(rep.quote_balance_ok);
        assert!(rep.terminator_valid);
        assert_eq!(rep.foreign_script_chars, 0);
    }
}
