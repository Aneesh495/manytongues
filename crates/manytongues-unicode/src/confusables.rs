//! Cross-script confusable / homoglyph detector and skeleton folding
//! to guard protected brand names, placeholders, and mixed-script tokens.

use manytongues_spec::ScriptCode;
use serde::{Deserialize, Serialize};

use crate::script::classify_char_script;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfusableFinding {
    pub token: String,
    pub byte_offset: usize,
    pub scripts_present: Vec<ScriptCode>,
    pub skeleton: String,
    pub reason: String,
}

/// Maps visually confusable Cyrillic, Greek, and mathematical characters to ASCII Latin skeleton.
pub fn confusable_char_skeleton(ch: char) -> char {
    match ch {
        // Cyrillic homoglyphs of Latin
        'А' => 'A', 'а' => 'a',
        'В' => 'B',
        'Е' => 'E', 'е' => 'e',
        'К' => 'K', 'к' => 'k',
        'М' => 'M',
        'Н' => 'H',
        'О' => 'O', 'о' => 'o',
        'Р' => 'P', 'р' => 'p',
        'С' => 'C', 'с' => 'c',
        'Т' => 'T',
        'Х' => 'X', 'х' => 'x',
        'у' => 'y',
        'І' => 'I', 'і' => 'i',
        'Ј' => 'J', 'ј' => 'j',
        'Ѕ' => 'S', 'ѕ' => 's',
        // Greek homoglyphs of Latin
        'Α' => 'A', 'α' => 'a',
        'Β' => 'B',
        'Ε' => 'E', 'ε' => 'e',
        'Ζ' => 'Z',
        'Η' => 'H',
        'Ι' => 'I', 'ι' => 'i',
        'Κ' => 'K',
        'Μ' => 'M',
        'Ν' => 'N',
        'Ο' => 'O', 'ο' => 'o',
        'Ρ' => 'P', 'ρ' => 'p',
        'Τ' => 'T',
        'Υ' => 'Y',
        'Χ' => 'X',
        'ν' => 'v',
        // Typographic variants
        '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{2013}' | '\u{2212}' => '-',
        _ => ch,
    }
}

/// Computes the visual skeleton of a string for homoglyph comparison.
pub fn skeleton_fold(text: &str) -> String {
    text.chars().map(confusable_char_skeleton).collect()
}

/// Inspects whitespace-delimited tokens for intra-word mixed-script homoglyphs
/// (e.g. Cyrillic 'а' inside a Latin brand identifier).
pub fn detect_confusables(text: &str, protected_brands: &[String]) -> Vec<ConfusableFinding> {
    let mut findings = Vec::new();
    let mut offset = 0usize;

    for raw in text.split_whitespace() {
        let pos = text[offset..].find(raw).map(|p| offset + p).unwrap_or(offset);
        offset = pos + raw.len();

        let mut scripts: Vec<ScriptCode> = Vec::new();
        for ch in raw.chars() {
            let sc = classify_char_script(ch);
            if sc != ScriptCode::Unknown && !scripts.contains(&sc) {
                scripts.push(sc);
            }
        }

        let skel = skeleton_fold(raw);
        if scripts.len() > 1 {
            findings.push(ConfusableFinding {
                token: raw.to_string(),
                byte_offset: pos,
                scripts_present: scripts,
                skeleton: skel.clone(),
                reason: "Mixed-script token contains visually confusable characters".to_string(),
            });
            continue;
        }

        for brand in protected_brands {
            if raw != brand && skel.eq_ignore_ascii_case(brand) {
                findings.push(ConfusableFinding {
                    token: raw.to_string(),
                    byte_offset: pos,
                    scripts_present: scripts.clone(),
                    skeleton: skel.clone(),
                    reason: format!("Token visually mimics protected brand '{brand}' via homoglyphs"),
                });
                break;
            }
        }
    }

    findings
}
