//! Script-aware numeral conversion and locale formatting for quantities,
//! percentages, and dates across ASCII, Arabic-Indic, Persian, and Devanagari scripts.

use manytongues_spec::LanguageId;
use serde::{Deserialize, Serialize};

use crate::placeholders::normalize_numeral_digits;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NumeralPolicy {
    PreserveSourceDigits,
    NormalizeAscii,
    LocalizeTargetDigits,
}

/// Converts ASCII digits `0..9` into the native numeral system of `target_lang`
/// when `LocalizeTargetDigits` is requested, or normalizes to ASCII.
pub fn convert_numerals(surface: &str, target_lang: &LanguageId, policy: NumeralPolicy) -> String {
    match policy {
        NumeralPolicy::PreserveSourceDigits => surface.to_string(),
        NumeralPolicy::NormalizeAscii => normalize_numeral_digits(surface),
        NumeralPolicy::LocalizeTargetDigits => {
            let ascii = normalize_numeral_digits(surface);
            let base: Option<u32> = match target_lang.iso639_3() {
                "arb" => Some(0x0660),
                "pes" | "urd" => Some(0x06F0),
                "hin" | "mar" => Some(0x0966),
                _ => None,
            };
            let Some(offset) = base else {
                return ascii;
            };
            ascii
                .chars()
                .map(|c| {
                    if c.is_ascii_digit() {
                        char::from_u32(offset + (c as u32 - '0' as u32)).unwrap_or(c)
                    } else {
                        c
                    }
                })
                .collect()
        }
    }
}

/// Reformats decimal/grouping separators for European vs Anglo/Indic numeric style.
pub fn format_quantity_for_locale(
    ascii_number: &str,
    target_lang: &LanguageId,
    policy: NumeralPolicy,
) -> String {
    // Separator localization is independent of the selected digit policy.
    let base = match policy {
        NumeralPolicy::PreserveSourceDigits => ascii_number.to_string(),
        _ => normalize_numeral_digits(ascii_number),
    };
    let localized_sep = match target_lang.iso639_3() {
        "fra" | "deu" | "spa" | "por" | "rus" | "ukr" | "bul" | "ell" => {
            // Convert plain decimal `12.5` -> `12,5` when unambiguous single decimal point
            if base.matches('.').count() == 1 && !base.contains(',') {
                base.replace('.', ",")
            } else {
                base
            }
        }
        _ => base,
    };
    convert_numerals(&localized_sep, target_lang, policy)
}
