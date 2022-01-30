//! Morphology-tolerant glossary slot matching allowing inflected target surface forms
//! (plural -s/-es, German/Romance case suffixes, Slavic stem overlap) without false misses.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MorphologyGlossaryHit {
    pub expected_term: String,
    pub matched_surface: Option<String>,
    pub exact_match: bool,
    pub inflection_prefix_match: bool,
    pub dice_similarity: f64,
}

fn strip_light_inflection(word: &str) -> &str {
    let lower_bytes = word.len();
    for suf in ["ations", "ation", "ments", "ment", "ieren", "ungen", "s", "es", "en", "er", "e"] {
        if lower_bytes > suf.len() + 3 && word.ends_with(suf) {
            return &word[..lower_bytes - suf.len()];
        }
    }
    word
}

fn bigram_dice(a: &str, b: &str) -> f64 {
    let ac: Vec<char> = a.chars().collect();
    let bc: Vec<char> = b.chars().collect();
    if ac.len() < 2 || bc.len() < 2 {
        return if a == b { 1.0 } else { 0.0 };
    }
    let aset: std::collections::HashSet<(char, char)> = ac.windows(2).map(|w| (w[0], w[1])).collect();
    let bset: std::collections::HashSet<(char, char)> = bc.windows(2).map(|w| (w[0], w[1])).collect();
    let inter = aset.intersection(&bset).count();
    (2.0 * inter as f64) / ((aset.len() + bset.len()) as f64)
}

/// Checks whether `expected_target_term` appears in `rendered_target` verbatim or as an
/// inflected morphological variant above Dice similarity threshold `0.78`.
pub fn match_glossary_with_morphology(
    rendered_target: &str,
    expected_target_term: &str,
    case_sensitive: bool,
) -> MorphologyGlossaryHit {
    let exp_clean = expected_target_term.trim();
    let haystack = if case_sensitive {
        rendered_target.to_string()
    } else {
        rendered_target.to_lowercase()
    };
    let needle = if case_sensitive {
        exp_clean.to_string()
    } else {
        exp_clean.to_lowercase()
    };

    if !needle.is_empty() && haystack.contains(&needle) {
        return MorphologyGlossaryHit {
            expected_term: expected_target_term.to_string(),
            matched_surface: Some(exp_clean.to_string()),
            exact_match: true,
            inflection_prefix_match: true,
            dice_similarity: 1.0,
        };
    }

    let needle_stem = strip_light_inflection(&needle);
    let mut best_sim = 0.0_f64;
    let mut best_tok: Option<String> = None;
    let mut prefix_ok = false;

    for raw_tok in rendered_target.split(|c: char| !c.is_alphanumeric()) {
        if raw_tok.is_empty() {
            continue;
        }
        let tok_cmp = if case_sensitive {
            raw_tok.to_string()
        } else {
            raw_tok.to_lowercase()
        };
        let sim = bigram_dice(&needle, &tok_cmp);
        let tok_stem = strip_light_inflection(&tok_cmp);
        let pfx = needle_stem.len() >= 4 && tok_stem.starts_with(needle_stem);
        if sim > best_sim || (pfx && !prefix_ok) {
            best_sim = sim;
            best_tok = Some(raw_tok.to_string());
            prefix_ok = pfx;
        }
    }

    MorphologyGlossaryHit {
        expected_term: expected_target_term.to_string(),
        matched_surface: if prefix_ok || best_sim >= 0.78 {
            best_tok
        } else {
            None
        },
        exact_match: false,
        inflection_prefix_match: prefix_ok || best_sim >= 0.78,
        dice_similarity: best_sim,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_exact_and_inflected_glossary_terms() {
        let exact = match_glossary_with_morphology(
            "Le budget de latence reste strict sur 12 partitions.",
            "budget de latence",
            false,
        );
        assert!(exact.exact_match);

        let inflected = match_glossary_with_morphology(
            "Toutes les latences restent surveillées.",
            "latence",
            false,
        );
        assert!(inflected.inflection_prefix_match);
        assert!(inflected.dice_similarity >= 0.78);
    }
}
