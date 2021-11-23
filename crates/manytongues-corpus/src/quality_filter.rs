//! Corpus hygiene filter catching mojibake, HTML tag leakage, unbalanced brackets,
//! and degenerate repetition before parallel pairs enter training shards.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CleaningVerdict {
    Clean,
    RejectedMojibake,
    RejectedHtmlLeakage,
    RejectedUnbalancedDelimiters,
    RejectedDegenerateRepetition,
}

/// Audits a single parallel sentence pair for encoding corruption and structural defects.
pub fn inspect_pair_hygiene(source: &str, target: &str) -> CleaningVerdict {
    for txt in [source, target] {
        if txt.contains('\u{FFFD}') || txt.contains("Ã©") || txt.contains("â€™") {
            return CleaningVerdict::RejectedMojibake;
        }
        if contains_html_tag(txt) {
            return CleaningVerdict::RejectedHtmlLeakage;
        }
        if has_unbalanced_brackets(txt) {
            return CleaningVerdict::RejectedUnbalancedDelimiters;
        }
        if has_excessive_char_run(txt, 7) {
            return CleaningVerdict::RejectedDegenerateRepetition;
        }
    }
    CleaningVerdict::Clean
}

fn contains_html_tag(s: &str) -> bool {
    for tag in ["<div", "<span", "<br", "<p>", "</p>", "<script", "<a href"] {
        if s.to_lowercase().contains(tag) {
            return true;
        }
    }
    false
}

fn has_unbalanced_brackets(s: &str) -> bool {
    let mut parens = 0i32;
    let mut square = 0i32;
    for ch in s.chars() {
        match ch {
            '(' => parens += 1,
            ')' => parens -= 1,
            '[' => square += 1,
            ']' => square -= 1,
            _ => {}
        }
        if parens < -1 || square < -1 {
            return true;
        }
    }
    parens.abs() > 2 || square.abs() > 2
}

fn has_excessive_char_run(s: &str, max_run: usize) -> bool {
    let mut prev: Option<char> = None;
    let mut run = 0usize;
    for ch in s.chars() {
        if Some(ch) == prev && !matches!(ch, '.' | '-' | '_') {
            run += 1;
            if run >= max_run {
                return true;
            }
        } else {
            prev = Some(ch);
            run = 1;
        }
    }
    false
}
