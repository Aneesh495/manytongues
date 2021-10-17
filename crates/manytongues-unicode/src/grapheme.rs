//! UAX #29 inspired Extended Grapheme Cluster segmentation handling Indic conjuncts
//! (consonant + virama + consonant + matra), Arabic combining marks, and Hangul Jamo.

use serde::{Deserialize, Serialize};

use crate::normalize::combining_class;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphemeSlice {
    pub start_byte: usize,
    pub end_byte: usize,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GraphemeBreakClass {
    Cr,
    Lf,
    Control,
    Extend,
    Zwj,
    Virama,
    Prepend,
    SpacingMark,
    HangulL,
    HangulV,
    HangulT,
    HangulLv,
    HangulLvt,
    RegionalIndicator,
    Other,
}

fn classify_gb(ch: char) -> GraphemeBreakClass {
    let cp = ch as u32;
    if ch == '\r' {
        return GraphemeBreakClass::Cr;
    }
    if ch == '\n' {
        return GraphemeBreakClass::Lf;
    }
    if ch == '\u{200D}' {
        return GraphemeBreakClass::Zwj;
    }
    if matches!(
        cp,
        0x094D | 0x09CD | 0x0A4D | 0x0ACD | 0x0B4D | 0x0BCD | 0x0C4D | 0x0CCD | 0x0D4D
    ) {
        return GraphemeBreakClass::Virama;
    }
    if cp < 0x20 || (0x7F..=0x9F).contains(&cp) {
        return GraphemeBreakClass::Control;
    }
    if (0x1100..=0x115F).contains(&cp) || (0xA960..=0xA97C).contains(&cp) {
        return GraphemeBreakClass::HangulL;
    }
    if (0x1160..=0x11A7).contains(&cp) || (0xD7B0..=0xD7C6).contains(&cp) {
        return GraphemeBreakClass::HangulV;
    }
    if (0x11A8..=0x11FF).contains(&cp) || (0xD7CB..=0xD7FB).contains(&cp) {
        return GraphemeBreakClass::HangulT;
    }
    if (0xAC00..=0xD7A3).contains(&cp) {
        if (cp - 0xAC00).is_multiple_of(28) {
            return GraphemeBreakClass::HangulLv;
        }
        return GraphemeBreakClass::HangulLvt;
    }
    if (0x1F1E6..=0x1F1FF).contains(&cp) {
        return GraphemeBreakClass::RegionalIndicator;
    }
    if matches!(
        cp,
        0x0903 | 0x093E..=0x0940 | 0x0949..=0x094C | 0x094E..=0x094F
        | 0x0982..=0x0983 | 0x09BE..=0x09C0 | 0x09C7..=0x09C8 | 0x09CB..=0x09CC
    ) {
        return GraphemeBreakClass::SpacingMark;
    }
    if cp == 0x200C || combining_class(ch) > 0 || is_combining_mark(cp) {
        return GraphemeBreakClass::Extend;
    }
    if matches!(cp, 0x0600..=0x0605 | 0x06DD | 0x070F | 0x08E2) {
        return GraphemeBreakClass::Prepend;
    }
    GraphemeBreakClass::Other
}

fn is_combining_mark(cp: u32) -> bool {
    (0x0300..=0x036F).contains(&cp)
        || (0x0483..=0x0489).contains(&cp)
        || (0x0591..=0x05BD).contains(&cp)
        || (0x064B..=0x065F).contains(&cp)
        || cp == 0x0670
        || (0x0900..=0x0902).contains(&cp)
        || cp == 0x093C
        || (0x0941..=0x0948).contains(&cp)
        || (0x0951..=0x0957).contains(&cp)
        || (0x0981..=0x0981).contains(&cp)
        || (0x09BC..=0x09BC).contains(&cp)
        || (0x09C1..=0x09C4).contains(&cp)
        || (0xFE00..=0xFE0F).contains(&cp)
}

/// Segments UTF-8 text into extended grapheme clusters with exact byte bounds.
pub fn grapheme_slices(text: &str) -> Vec<GraphemeSlice> {
    if text.is_empty() {
        return Vec::new();
    }
    let chars: Vec<(usize, char, GraphemeBreakClass)> = text
        .char_indices()
        .map(|(i, c)| (i, c, classify_gb(c)))
        .collect();

    let mut out = Vec::new();
    let mut cluster_start = 0usize;
    let mut ri_run = 0usize;

    for i in 1..chars.len() {
        let prev = chars[i - 1].2;
        let curr = chars[i].2;
        if prev == GraphemeBreakClass::RegionalIndicator {
            ri_run += 1;
        } else {
            ri_run = 0;
        }

        let no_break = match (prev, curr) {
            (GraphemeBreakClass::Cr, GraphemeBreakClass::Lf) => true,
            (GraphemeBreakClass::Control | GraphemeBreakClass::Cr | GraphemeBreakClass::Lf, _) => false,
            (_, GraphemeBreakClass::Control | GraphemeBreakClass::Cr | GraphemeBreakClass::Lf) => false,
            (GraphemeBreakClass::HangulL, GraphemeBreakClass::HangulL | GraphemeBreakClass::HangulV | GraphemeBreakClass::HangulLv | GraphemeBreakClass::HangulLvt) => true,
            (GraphemeBreakClass::HangulLv | GraphemeBreakClass::HangulV, GraphemeBreakClass::HangulV | GraphemeBreakClass::HangulT) => true,
            (GraphemeBreakClass::HangulLvt | GraphemeBreakClass::HangulT, GraphemeBreakClass::HangulT) => true,
            (_, GraphemeBreakClass::Extend | GraphemeBreakClass::Zwj | GraphemeBreakClass::Virama | GraphemeBreakClass::SpacingMark) => true,
            (GraphemeBreakClass::Prepend, _) => true,
            (GraphemeBreakClass::Zwj | GraphemeBreakClass::Virama, GraphemeBreakClass::Other) => true,
            (GraphemeBreakClass::RegionalIndicator, GraphemeBreakClass::RegionalIndicator) => ri_run % 2 == 1,
            _ => false,
        };

        if !no_break {
            let end_byte = chars[i].0;
            out.push(GraphemeSlice {
                start_byte: cluster_start,
                end_byte,
                text: text[cluster_start..end_byte].to_string(),
            });
            cluster_start = end_byte;
        }
    }

    out.push(GraphemeSlice {
        start_byte: cluster_start,
        end_byte: text.len(),
        text: text[cluster_start..].to_string(),
    });
    out
}

/// Counts extended grapheme clusters in `text`.
pub fn grapheme_count(text: &str) -> usize {
    grapheme_slices(text).len()
}

/// Safely truncates `text` to at most `max_clusters` without splitting combining marks or virama conjuncts.
pub fn truncate_graphemes(text: &str, max_clusters: usize) -> String {
    let slices = grapheme_slices(text);
    if slices.len() <= max_clusters {
        return text.to_string();
    }
    if max_clusters == 0 {
        return String::new();
    }
    let end = slices[max_clusters - 1].end_byte;
    text[..end].to_string()
}
