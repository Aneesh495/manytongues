//! Diacritic stripping and orthographic folding helpers for fuzzy lexicon matching.

/// Strips Latin, Greek, Arabic tashkeel, and Cyrillic `ё -> е` diacritics for canonical lookup.
pub fn strip_diacritics_for_lookup(text: &str) -> String {
    let nfd = crate::normalize::normalize_text(text, crate::normalize::NormalizationForm::Nfd);
    let mut out = String::with_capacity(nfd.len());
    for ch in nfd.chars() {
        if crate::normalize::combining_class(ch) != 0 {
            continue;
        }
        let mapped = match ch {
            'ё' => 'е',
            'Ё' => 'Е',
            'ά' => 'α',
            'έ' => 'ε',
            'ή' => 'η',
            'ί' => 'ι',
            'ό' => 'ο',
            'ύ' => 'υ',
            'ώ' => 'ω',
            'ς' => 'σ',
            _ => ch,
        };
        out.push(mapped);
    }
    out
}
