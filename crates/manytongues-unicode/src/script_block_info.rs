//! Detailed Unicode block inventory, code-point block classification, and
//! combining diacritic / ZWNJ / bidi-control density diagnostics.

use std::collections::BTreeMap;

use manytongues_spec::ScriptCode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnicodeBlockSummary {
    pub total_chars: usize,
    pub combining_marks: usize,
    pub combining_mark_ratio: f64,
    pub zero_width_controls: usize,
    pub block_counts: BTreeMap<String, usize>,
    pub anomalous_combining_density: bool,
}

/// Maps a Unicode scalar value to its canonical UCD block label covering all launch
/// and unseen writing systems.
pub fn unicode_block_name(ch: char) -> &'static str {
    let cp = ch as u32;
    match cp {
        0x0000..=0x007F => "BasicLatin",
        0x0080..=0x00FF => "Latin1Supplement",
        0x0100..=0x017F => "LatinExtendedA",
        0x0180..=0x024F => "LatinExtendedB",
        0x0300..=0x036F => "CombiningDiacriticalMarks",
        0x0370..=0x03FF => "GreekAndCoptic",
        0x0400..=0x04FF => "Cyrillic",
        0x0500..=0x052F => "CyrillicSupplement",
        0x0600..=0x06FF => "Arabic",
        0x0750..=0x077F => "ArabicSupplement",
        0x0900..=0x097F => "Devanagari",
        0x0980..=0x09FF => "Bengali",
        0x1E00..=0x1EFF => "LatinExtendedAdditional",
        0x1F00..=0x1FFF => "GreekExtended",
        0x2000..=0x206F => "GeneralPunctuation",
        0x20A0..=0x20CF => "CurrencySymbols",
        0x2190..=0x21FF | 0x2700..=0x27BF => "SymbolsAndArrows",
        0xFB50..=0xFDFF | 0xFE70..=0xFEFF => "ArabicPresentationForms",
        _ => "OtherUnicode",
    }
}

/// Returns true if `ch` is a Unicode combining diacritic / harakat / Indic matra mark.
pub fn is_combining_or_mark(ch: char) -> bool {
    let cp = ch as u32;
    matches!(
        cp,
        0x0300..=0x036F
            | 0x0610..=0x061A
            | 0x064B..=0x065F
            | 0x0670
            | 0x0900..=0x0903
            | 0x093A..=0x094F
            | 0x0951..=0x0957
            | 0x0981..=0x0983
            | 0x09BC..=0x09CD
    )
}

/// Inspects code-point block distribution and checks for Zalgo/excessive combining mark attacks.
pub fn inspect_unicode_blocks(text: &str) -> UnicodeBlockSummary {
    let mut total_chars = 0usize;
    let mut combining_marks = 0usize;
    let mut zero_width_controls = 0usize;
    let mut block_counts = BTreeMap::new();

    for ch in text.chars() {
        total_chars += 1;
        *block_counts
            .entry(unicode_block_name(ch).to_string())
            .or_insert(0) += 1;
        if is_combining_or_mark(ch) {
            combining_marks += 1;
        }
        if matches!(
            ch,
            '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{2066}' | '\u{2067}' | '\u{2068}' | '\u{2069}'
        ) {
            zero_width_controls += 1;
        }
    }

    let ratio = combining_marks as f64 / total_chars.max(1) as f64;
    UnicodeBlockSummary {
        total_chars,
        combining_marks,
        combining_mark_ratio: ratio,
        zero_width_controls,
        block_counts,
        anomalous_combining_density: total_chars >= 12 && ratio > 0.55,
    }
}

/// Maps expected `ScriptCode` to primary Unicode block identifiers.
pub fn primary_block_for_script(script: ScriptCode) -> &'static str {
    match script {
        ScriptCode::Latn => "BasicLatin",
        ScriptCode::Cyrl => "Cyrillic",
        ScriptCode::Arab => "Arabic",
        ScriptCode::Deva => "Devanagari",
        ScriptCode::Grek => "GreekAndCoptic",
        ScriptCode::Beng => "Bengali",
        ScriptCode::Hebr => "Hebrew",
        ScriptCode::Hani => "CJKUnifiedIdeographs",
        ScriptCode::Hang => "HangulSyllables",
        ScriptCode::Kana => "Katakana",
        ScriptCode::Hira => "Hiragana",
        ScriptCode::Unknown => "OtherUnicode",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_multi_script_blocks_and_flags_excessive_combining() {
        let rep = inspect_unicode_blocks("NovaCore दिल्ली Москва مرحبا Αθήνα");
        assert!(rep.block_counts.contains_key("Devanagari"));
        assert!(rep.block_counts.contains_key("Cyrillic"));
        assert!(rep.block_counts.contains_key("Arabic"));
        assert!(rep.block_counts.contains_key("GreekAndCoptic"));
        assert!(!rep.anomalous_combining_density);

        let zalgo = format!("A{}", "\u{0301}".repeat(20));
        let z_rep = inspect_unicode_blocks(&zalgo);
        assert!(z_rep.anomalous_combining_density);
    }
}
