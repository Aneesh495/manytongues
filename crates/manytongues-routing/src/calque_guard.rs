//! Cross-language false-friend and literal idiom/calque detector with curated
//! multilingual lexical traps and corrective hints.

use manytongues_spec::LanguageId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FalseFriendRule {
    pub source_lang: &'static str,
    pub target_lang: &'static str,
    pub source_word: &'static str,
    pub deceptive_cognate: &'static str,
    pub intended_gloss: &'static str,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalqueAlert {
    pub source_word: String,
    pub observed_cognate: String,
    pub recommended_gloss: String,
    pub severity: String,
}

const FALSE_FRIENDS: &[FalseFriendRule] = &[
    FalseFriendRule { source_lang: "eng", target_lang: "spa", source_word: "actually", deceptive_cognate: "actualmente", intended_gloss: "de hecho / en realidad" },
    FalseFriendRule { source_lang: "eng", target_lang: "spa", source_word: "embarrassed", deceptive_cognate: "embarazada", intended_gloss: "avergonzado" },
    FalseFriendRule { source_lang: "eng", target_lang: "spa", source_word: "library", deceptive_cognate: "librería", intended_gloss: "biblioteca" },
    FalseFriendRule { source_lang: "eng", target_lang: "spa", source_word: "sensible", deceptive_cognate: "sensible", intended_gloss: "sensato" },
    FalseFriendRule { source_lang: "eng", target_lang: "fra", source_word: "actually", deceptive_cognate: "actuellement", intended_gloss: "en fait" },
    FalseFriendRule { source_lang: "eng", target_lang: "fra", source_word: "attend", deceptive_cognate: "attendre", intended_gloss: "assister à" },
    FalseFriendRule { source_lang: "eng", target_lang: "fra", source_word: "library", deceptive_cognate: "librairie", intended_gloss: "bibliothèque" },
    FalseFriendRule { source_lang: "eng", target_lang: "deu", source_word: "gift", deceptive_cognate: "Gift", intended_gloss: "Geschenk" },
    FalseFriendRule { source_lang: "eng", target_lang: "deu", source_word: "become", deceptive_cognate: "bekommen", intended_gloss: "werden" },
    FalseFriendRule { source_lang: "eng", target_lang: "por", source_word: "pretend", deceptive_cognate: "pretender", intended_gloss: "fingir" },
    FalseFriendRule { source_lang: "eng", target_lang: "por", source_word: "push", deceptive_cognate: "puxar", intended_gloss: "empurrar" },
    FalseFriendRule { source_lang: "rus", target_lang: "ukr", source_word: "неделя", deceptive_cognate: "неділя", intended_gloss: "тиждень" },
    FalseFriendRule { source_lang: "rus", target_lang: "bul", source_word: "майка", deceptive_cognate: "майка", intended_gloss: "тениска" },
    FalseFriendRule { source_lang: "hin", target_lang: "mar", source_word: "शिक्षा", deceptive_cognate: "शिक्षा", intended_gloss: "शिक्षण" },
];

/// Returns all documented false-friend lexical traps for `(src_lang, tgt_lang)`.
pub fn rules_for_pair(src_lang: &LanguageId, tgt_lang: &LanguageId) -> Vec<&'static FalseFriendRule> {
    FALSE_FRIENDS
        .iter()
        .filter(|r| r.source_lang == src_lang.iso639_3() && r.target_lang == tgt_lang.iso639_3())
        .collect()
}

/// Scans `(source_text, target_hypothesis)` for deceptive cognate mistranslations.
pub fn detect_false_friends(
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
    source_text: &str,
    target_hypothesis: &str,
) -> Vec<CalqueAlert> {
    let s_low = source_text.to_lowercase();
    let t_low = target_hypothesis.to_lowercase();
    let mut alerts = Vec::new();

    for rule in rules_for_pair(src_lang, tgt_lang) {
        let s_match = contains_word(&s_low, &rule.source_word.to_lowercase());
        let t_match = contains_word(&t_low, &rule.deceptive_cognate.to_lowercase());
        if s_match && t_match {
            alerts.push(CalqueAlert {
                source_word: rule.source_word.to_string(),
                observed_cognate: rule.deceptive_cognate.to_string(),
                recommended_gloss: rule.intended_gloss.to_string(),
                severity: "high".to_string(),
            });
        }
    }

    alerts
}

fn contains_word(haystack: &str, word: &str) -> bool {
    haystack
        .split(|c: char| !c.is_alphanumeric())
        .any(|tok| tok == word)
}
