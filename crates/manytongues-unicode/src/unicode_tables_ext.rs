//! Extended Unicode normalization helpers: Greek polytonic-to-monotonic folding,
//! Russian Yo-folding for fuzzy lookup, and locale-safe decimal grouping normalization.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NormalizationDelta {
    pub original: String,
    pub folded: String,
    pub changed_chars: usize,
}

/// Folds polytonic Greek vowels with rough/smooth breathing or grave/circumflex marks
/// into standard Modern Greek monotonic forms for consistent tokenization.
pub fn fold_polytonic_greek(text: &str) -> NormalizationDelta {
    let mut folded = String::with_capacity(text.len());
    let mut changed_chars = 0usize;

    for ch in text.chars() {
        let mapped = match ch {
            // Alpha with breathing/grave/circumflex -> α / ά / Α / Ά
            'ἀ' | 'ἁ' | 'ἂ' | 'ἃ' | 'ἄ' | 'ἅ' | 'ἆ' | 'ἇ' | 'ᾀ' | 'ᾁ' | 'ᾄ' | 'ᾅ' | 'ᾰ' | 'ᾱ'
            | 'ᾲ' | 'ᾳ' | 'ᾴ' | 'ᾶ' | 'ᾷ' => 'α',
            'ὰ' => 'ά',
            'Ἀ' | 'Ἁ' | 'Ἂ' | 'Ἃ' | 'Ἄ' | 'Ἅ' | 'Ἆ' | 'Ἇ' => 'Α',
            'Ὰ' => 'Ά',
            // Epsilon
            'ἐ' | 'ἑ' | 'ἒ' | 'ἓ' | 'ἔ' | 'ἕ' => 'ε',
            'ὲ' => 'έ',
            'Ἐ' | 'Ἑ' | 'Ἒ' | 'Ἓ' | 'Ἔ' | 'Ἕ' => 'Ε',
            'Ὲ' => 'Έ',
            // Eta
            'ἠ' | 'ἡ' | 'ἢ' | 'ἣ' | 'ἤ' | 'ἥ' | 'ἦ' | 'ἧ' | 'ᾐ' | 'ᾑ' | 'ῂ' | 'ῃ' | 'ῄ'
            | 'ῆ' | 'ῇ' => 'η',
            'ὴ' => 'ή',
            'Ἠ' | 'Ἡ' | 'Ἢ' | 'Ἣ' | 'Ἤ' | 'Ἥ' | 'Ἦ' | 'Ἧ' => 'Η',
            'Ὴ' => 'Ή',
            // Iota
            'ἰ' | 'ἱ' | 'ἲ' | 'ἳ' | 'ἴ' | 'ἵ' | 'ἶ' | 'ἷ' | 'ῐ' | 'ῑ' | 'ῒ' | 'ΐ' | 'ῖ'
            | 'ῗ' => 'ι',
            'ὶ' => 'ί',
            'Ἰ' | 'Ἱ' | 'Ἲ' | 'Ἳ' | 'Ἴ' | 'Ἵ' | 'Ἶ' | 'Ἷ' => 'Ι',
            // Omicron
            'ὀ' | 'ὁ' | 'ὂ' | 'ὃ' | 'ὄ' | 'ὅ' => 'ο',
            'ὸ' => 'ό',
            'Ὀ' | 'Ὁ' | 'Ὂ' | 'Ὃ' | 'Ὄ' | 'Ὅ' => 'Ο',
            // Upsilon
            'ὐ' | 'ὑ' | 'ὒ' | 'ὓ' | 'ὔ' | 'ὕ' | 'ὖ' | 'ὗ' | 'ῠ' | 'ῡ' | 'ῢ' | 'ΰ' | 'ῦ'
            | 'ῧ' => 'υ',
            'ὺ' => 'ύ',
            'Ὑ' | 'Ὓ' | 'Ὕ' | 'Ὗ' => 'Υ',
            // Omega
            'ὠ' | 'ὡ' | 'ὢ' | 'ὣ' | 'ὤ' | 'ὥ' | 'ὦ' | 'ὧ' | 'ᾠ' | 'ᾡ' | 'ῲ' | 'ῳ' | 'ῴ'
            | 'ῶ' | 'ῷ' => 'ω',
            'ὼ' => 'ώ',
            'Ὠ' | 'Ὡ' | 'Ὢ' | 'Ὣ' | 'Ὤ' | 'Ὥ' | 'Ὦ' | 'Ὧ' => 'Ω',
            // Rho with breathing
            'ῤ' | 'ῥ' => 'ρ',
            'Ῥ' => 'Ρ',
            _ => ch,
        };
        if mapped != ch {
            changed_chars += 1;
        }
        folded.push(mapped);
    }

    NormalizationDelta {
        original: text.to_string(),
        folded,
        changed_chars,
    }
}

/// Folds optional Cyrillic `ё/Ё` -> `е/Е` and `ў/Ў` comparisons for fuzzy TM lookup.
pub fn fold_cyrillic_lookup(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'ё' => 'е',
            'Ё' => 'Е',
            _ => c,
        })
        .collect()
}

/// Converts ASCII numeric decimal point/thousands grouping between Anglo (`1,234.56`)
/// and Continental European (`1.234,56`) representations safely on isolated number strings.
pub fn convert_decimal_grouping(num_token: &str, european_comma_decimal: bool) -> String {
    let trimmed = num_token.trim();
    if european_comma_decimal {
        // e.g. "1,234.56" -> "1.234,56"
        trimmed
            .chars()
            .map(|c| match c {
                ',' => '.',
                '.' => ',',
                _ => c,
            })
            .collect()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_polytonic_greek_and_converts_number_grouping() {
        let g = fold_polytonic_greek("Ἐν ἀρχῇ ἦν ὁ λόγος");
        assert!(g.changed_chars >= 4);
        assert_eq!(g.folded, "Εν αρχη ην ο λόγος");

        assert_eq!(fold_cyrillic_lookup("Ещё раз"), "Еще раз");
        assert_eq!(convert_decimal_grouping("1,234.56", true), "1.234,56");
    }
}
