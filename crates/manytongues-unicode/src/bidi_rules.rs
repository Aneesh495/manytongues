//! UAX #9 directional bracket mirroring, isolate nesting balance validator,
//! and mixed LTR-inside-RTL numeric/token embedding verification.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BidiBalanceReport {
    pub isolate_opens: usize,
    pub isolate_closes: usize,
    pub isolates_balanced: bool,
    pub bracket_pairs_balanced: bool,
    pub unclosed_brackets: Vec<char>,
    pub embedded_ltr_numeric_spans: usize,
    pub warnings: Vec<String>,
}

/// Returns the Unicode UAX #9 bidi mirrored counterpart for paired brackets/guillemets.
pub fn bidi_mirrored_pair(ch: char) -> Option<char> {
    match ch {
        '(' => Some(')'),
        ')' => Some('('),
        '[' => Some(']'),
        ']' => Some('['),
        '{' => Some('}'),
        '}' => Some('{'),
        '<' => Some('>'),
        '>' => Some('<'),
        '«' => Some('»'),
        '»' => Some('«'),
        _ => None,
    }
}

/// Validates UAX #9 FSI/LRI/RLI .. PDI isolate nesting, bracket matching, and
/// checks whether LTR numeric sequences inside RTL text carry proper isolation.
pub fn audit_bidi_balance(text: &str) -> BidiBalanceReport {
    let mut isolate_depth = 0isize;
    let mut isolate_opens = 0usize;
    let mut isolate_closes = 0usize;
    let mut min_depth = 0isize;

    let mut bracket_stack: Vec<char> = Vec::new();
    let mut unclosed_brackets = Vec::new();

    let mut has_rtl = false;
    let mut embedded_ltr_numeric_spans = 0usize;
    let mut in_digits = false;

    for ch in text.chars() {
        if ('\u{0600}'..='\u{06FF}').contains(&ch) || ('\u{0590}'..='\u{05FF}').contains(&ch) {
            has_rtl = true;
        }
        match ch {
            '\u{2066}' | '\u{2067}' | '\u{2068}' => {
                // LRI, RLI, FSI
                isolate_opens += 1;
                isolate_depth += 1;
            }
            '\u{2069}' => {
                // PDI
                isolate_closes += 1;
                isolate_depth -= 1;
                if isolate_depth < min_depth {
                    min_depth = isolate_depth;
                }
            }
            '(' | '[' | '{' | '«' => bracket_stack.push(ch),
            ')' | ']' | '}' | '»' => {
                let expected = bidi_mirrored_pair(ch);
                if bracket_stack.last().copied() == expected {
                    bracket_stack.pop();
                } else {
                    unclosed_brackets.push(ch);
                }
            }
            _ => {}
        }

        if ch.is_ascii_digit() {
            if !in_digits {
                in_digits = true;
                embedded_ltr_numeric_spans += 1;
            }
        } else if !matches!(ch, '.' | ',' | '%') {
            in_digits = false;
        }
    }

    unclosed_brackets.extend(bracket_stack.iter().copied());
    let isolates_balanced = isolate_depth == 0 && min_depth == 0;
    let bracket_pairs_balanced = unclosed_brackets.is_empty();

    let mut warnings = Vec::new();
    if !isolates_balanced {
        warnings.push(format!(
            "Unbalanced bidi isolate markers: {isolate_opens} opens vs {isolate_closes} PDI closes"
        ));
    }
    if !bracket_pairs_balanced {
        warnings.push(format!(
            "Unbalanced directional brackets: {:?}",
            unclosed_brackets
        ));
    }
    if has_rtl && embedded_ltr_numeric_spans > 0 && isolate_opens == 0 {
        warnings.push(
            "RTL segment embeds ASCII numeric/entity spans without FSI/PDI bidi isolates".to_string(),
        );
    }

    BidiBalanceReport {
        isolate_opens,
        isolate_closes,
        isolates_balanced,
        bracket_pairs_balanced,
        unclosed_brackets,
        embedded_ltr_numeric_spans,
        warnings,
    }
}

/// Explicitly balances any unclosed FSI/LRI/RLI markers by appending missing PDI (`U+2069`).
pub fn repair_bidi_isolates(text: &str) -> String {
    let mut open_count = 0usize;
    let mut close_count = 0usize;
    for ch in text.chars() {
        if matches!(ch, '\u{2066}' | '\u{2067}' | '\u{2068}') {
            open_count += 1;
        } else if ch == '\u{2069}' && open_count > close_count {
            close_count += 1;
        }
    }
    let mut out = text.to_string();
    for _ in 0..open_count.saturating_sub(close_count) {
        out.push('\u{2069}');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_isolate_nesting_and_bracket_mirroring() {
        assert_eq!(bidi_mirrored_pair('«'), Some('»'));
        let wrapped = "\u{2067}تم تقليل الكمون بنسبة \u{2068}34.5%\u{2069} عبر (12).\u{2069}";
        let rep = audit_bidi_balance(wrapped);
        assert!(rep.isolates_balanced);
        assert!(rep.bracket_pairs_balanced);
        assert!(rep.warnings.is_empty());

        let broken = "\u{2068}NovaCore";
        let fixed = repair_bidi_isolates(broken);
        assert!(audit_bidi_balance(&fixed).isolates_balanced);
    }
}
