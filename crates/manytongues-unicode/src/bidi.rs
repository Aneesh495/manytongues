//! Bidirectional (UAX #9 inspired) directional run analysis and safe isolate wrapping
//! for mixed RTL (Arabic/Persian/Hebrew) and LTR (Latin/Cyrillic/Devanagari/Greek) text.

use manytongues_spec::ScriptDirection;
use serde::{Deserialize, Serialize};

use crate::script::classify_char_script;

/// Simplified Unicode Bidirectional Character Class.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BidiClass {
    StrongLtr,
    StrongRtl,
    EuropeanNumber,
    ArabicNumber,
    Neutral,
    Whitespace,
}

/// Contiguous directional run within a logical UTF-8 string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BidiRun {
    pub start_byte: usize,
    pub end_byte: usize,
    pub text: String,
    pub direction: ScriptDirection,
    pub level: u8,
}

/// Classifies an individual Unicode scalar value for directional run segmentation.
pub fn classify_bidi_char(ch: char) -> BidiClass {
    let cp = ch as u32;
    if ch.is_whitespace() {
        return BidiClass::Whitespace;
    }
    if ch.is_ascii_digit() || ('\u{0966}'..='\u{096F}').contains(&ch) {
        return BidiClass::EuropeanNumber;
    }
    if ('\u{0660}'..='\u{0669}').contains(&ch) || ('\u{06F0}'..='\u{06F9}').contains(&ch) {
        return BidiClass::ArabicNumber;
    }
    // Arabic, Hebrew, Syriac, Thaana
    if (0x0590..=0x08FF).contains(&cp) || (0xFB1D..=0xFEFF).contains(&cp) {
        return BidiClass::StrongRtl;
    }
    let sc = classify_char_script(ch);
    if sc != manytongues_spec::ScriptCode::Unknown {
        return match sc.direction() {
            ScriptDirection::RightToLeft => BidiClass::StrongRtl,
            ScriptDirection::LeftToRight => BidiClass::StrongLtr,
        };
    }
    BidiClass::Neutral
}

/// Segments mixed-direction text into explicit logical directional runs.
pub fn analyze_bidi_runs(text: &str, base_dir: ScriptDirection) -> Vec<BidiRun> {
    if text.is_empty() {
        return Vec::new();
    }
    let base_level = match base_dir {
        ScriptDirection::LeftToRight => 0u8,
        ScriptDirection::RightToLeft => 1u8,
    };

    let mut chars_info: Vec<(usize, char, BidiClass)> = text
        .char_indices()
        .map(|(idx, ch)| (idx, ch, classify_bidi_char(ch)))
        .collect();

    // Resolve neutral/whitespace spans using adjacent strong directional classes
    for i in 0..chars_info.len() {
        if matches!(chars_info[i].2, BidiClass::Neutral | BidiClass::Whitespace) {
            let prev_strong = chars_info[..i]
                .iter()
                .rev()
                .find(|(_, _, c)| matches!(c, BidiClass::StrongLtr | BidiClass::StrongRtl))
                .map(|(_, _, c)| *c);
            let next_strong = chars_info[i + 1..]
                .iter()
                .find(|(_, _, c)| matches!(c, BidiClass::StrongLtr | BidiClass::StrongRtl))
                .map(|(_, _, c)| *c);
            if let (Some(p), Some(n)) = (prev_strong, next_strong)
                && p == n
            {
                chars_info[i].2 = p;
            }
        }
    }

    let resolve_level = |c: BidiClass| -> (ScriptDirection, u8) {
        match c {
            BidiClass::StrongLtr => (ScriptDirection::LeftToRight, if base_level == 0 { 0 } else { 2 }),
            BidiClass::StrongRtl => (ScriptDirection::RightToLeft, 1),
            BidiClass::EuropeanNumber => (ScriptDirection::LeftToRight, if base_level == 0 { 0 } else { 2 }),
            BidiClass::ArabicNumber => (ScriptDirection::LeftToRight, if base_level == 0 { 2 } else { 2 }),
            BidiClass::Neutral | BidiClass::Whitespace => (base_dir, base_level),
        }
    };

    let mut runs: Vec<BidiRun> = Vec::new();
    for (idx, ch, cls) in chars_info {
        let (dir, level) = resolve_level(cls);
        let end = idx + ch.len_utf8();
        if let Some(last) = runs.last_mut()
            && last.direction == dir
            && last.level == level
            && last.end_byte == idx
        {
            last.end_byte = end;
            last.text.push(ch);
            continue;
        }
        runs.push(BidiRun {
            start_byte: idx,
            end_byte: end,
            text: ch.to_string(),
            direction: dir,
            level,
        });
    }
    runs
}

/// Wraps embedded opposite-direction runs with Unicode U+2066..U+2069 isolates
/// so RTL targets preserve LTR code/brand/URL spans without visual reordering corruption.
pub fn wrap_bidi_isolates(text: &str, base_dir: ScriptDirection) -> String {
    let runs = analyze_bidi_runs(text, base_dir);
    let mut out = String::with_capacity(text.len() + 16);
    for run in runs {
        if run.direction != base_dir && run.text.trim().len() >= 2 {
            let isolate = match run.direction {
                ScriptDirection::LeftToRight => '\u{2066}', // LRI
                ScriptDirection::RightToLeft => '\u{2067}', // RLI
            };
            out.push(isolate);
            out.push_str(&run.text);
            out.push('\u{2069}'); // PDI
        } else {
            out.push_str(&run.text);
        }
    }
    out
}

/// Strips Unicode directional formatting characters for clean canonical token matching.
pub fn strip_bidi_controls(text: &str) -> String {
    text.chars()
        .filter(|&c| {
            !matches!(
                c,
                '\u{200E}'
                    | '\u{200F}'
                    | '\u{202A}'..='\u{202E}'
                    | '\u{2066}'..='\u{2069}'
            )
        })
        .collect()
}
