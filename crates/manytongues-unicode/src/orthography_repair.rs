//! Deterministic post-decode orthographic spacing, punctuation, and quote
//! repair utilities grounded in language orthographic profiles.

use manytongues_spec::LanguageId;
use serde::{Deserialize, Serialize};

use crate::script_profiles::orthographic_profile;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrthographyRepairReport {
    pub repaired_text: String,
    pub rules_applied: Vec<String>,
}

/// Repairs spacing before double punctuation (French `« ... »`, `;`, `:`, `?`, `!`),
/// sentence terminators (Hindi danda `।`, Arabic `؟`), and ASCII double-quotes -> locale quotes.
pub fn repair_spacing_punctuation(text: &str, lang: &LanguageId) -> OrthographyRepairReport {
    let prof = orthographic_profile(lang);
    let mut out = text.trim().to_string();
    let mut rules_applied = Vec::new();

    // Collapse repeated spaces (excluding protected newlines)
    while out.contains("  ") {
        out = out.replace("  ", " ");
    }

    // Remove stray spaces before commas/periods across all languages
    for punct in [" ,", " ."] {
        if out.contains(punct) {
            out = out.replace(punct, punct.trim());
            rules_applied.push("collapse_pre_comma_period_space".to_string());
        }
    }

    if prof.space_before_double_punct {
        // French typographic thin/nbsp convention before ? ! : ;
        for dp in ['?', '!', ';'] {
            let unspaced_pattern = format!("{dp}");
            if out.contains(&unspaced_pattern) {
                let mut rebuilt = String::with_capacity(out.len() + 8);
                let chars: Vec<char> = out.chars().collect();
                for (i, &c) in chars.iter().enumerate() {
                    if c == dp && i > 0 && !chars[i - 1].is_whitespace() && chars[i - 1] != dp {
                        rebuilt.push('\u{202F}');
                    }
                    rebuilt.push(c);
                }
                if rebuilt != out {
                    out = rebuilt;
                    rules_applied.push("french_nbsp_before_double_punct".to_string());
                }
            }
        }
    } else {
        // Ensure no stray ASCII space precedes ? ! ;
        for dp in [" ?", " !", " ;"] {
            if out.contains(dp) {
                out = out.replace(dp, dp.trim());
                rules_applied.push("strip_pre_double_punct_space".to_string());
            }
        }
    }

    // Hindi danda normalization for trailing ASCII period when Devanagari letters dominate
    if lang.iso639_3() == "hin" && out.ends_with('.') && out.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c)) {
        out.pop();
        out.push('।');
        rules_applied.push("hindi_trailing_danda".to_string());
    }

    // Arabic question mark & comma localization when Arabic script dominates
    if lang.iso639_3() == "arb" && out.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) {
        if out.contains('?') {
            out = out.replace('?', "؟");
            rules_applied.push("arabic_question_mark".to_string());
        }
        if out.contains(", ") {
            out = out.replace(", ", "، ");
            rules_applied.push("arabic_comma".to_string());
        }
    }

    // Greek semicolon question mark convention (? -> ;)
    if lang.iso639_3() == "ell" && out.ends_with('?') {
        out.pop();
        out.push(';');
        rules_applied.push("greek_erotimatiko".to_string());
    }

    // Paired ASCII quotation mark conversion to locale-authentic quotes
    if out.contains('"') {
        let mut rebuilt = String::with_capacity(out.len() + 8);
        let mut opening = true;
        for ch in out.chars() {
            if ch == '"' {
                rebuilt.push_str(if opening {
                    prof.primary_open_quote
                } else {
                    prof.primary_close_quote
                });
                opening = !opening;
            } else {
                rebuilt.push(ch);
            }
        }
        out = rebuilt;
        rules_applied.push("locale_quote_conversion".to_string());
    }

    OrthographyRepairReport {
        repaired_text: out,
        rules_applied,
    }
}

/// Inserts French elision apostrophes if broken (`l e` / `l '` -> `l'`).
pub fn repair_clitic_spacing(text: &str, lang: &LanguageId) -> String {
    let prof = orthographic_profile(lang);
    let mut out = text.to_string();
    for clitic in prof.clitic_prefixes {
        if let Some(stem) = clitic.strip_suffix('\'') {
            let broken = format!("{stem} ' ");
            let broken2 = format!("{stem}' ");
            if out.contains(&broken) {
                out = out.replace(&broken, clitic);
            }
            if out.contains(&broken2) {
                out = out.replace(&broken2, clitic);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs_french_arabic_hindi_greek_punctuation() {
        let fra = LanguageId::parse("fra_Latn").unwrap();
        let fr_rep = repair_spacing_punctuation("Vraiment? Oui , dit-il \"exact\".", &fra);
        assert!(fr_rep.repaired_text.contains('\u{202F}'));
        assert!(fr_rep.repaired_text.contains('«'));
        assert!(!fr_rep.repaired_text.contains(" ,"));

        let hin = LanguageId::parse("hin_Deva").unwrap();
        let hi_rep = repair_spacing_punctuation("नमस्ते दुनिया.", &hin);
        assert!(hi_rep.repaired_text.ends_with('।'));

        let arb = LanguageId::parse("arb_Arab").unwrap();
        let ar_rep = repair_spacing_punctuation("مرحبا?", &arb);
        assert!(ar_rep.repaired_text.ends_with('؟'));

        let ell = LanguageId::parse("ell_Grek").unwrap();
        let el_rep = repair_spacing_punctuation("Τι κάνεις?", &ell);
        assert!(el_rep.repaired_text.ends_with(';'));
    }

    #[test]
    fn repairs_french_clitic_gaps() {
        let fra = LanguageId::parse("fra_Latn").unwrap();
        assert_eq!(
            repair_clitic_spacing("l' eau et d ' accord", &fra),
            "l'eau et d'accord"
        );
    }
}
