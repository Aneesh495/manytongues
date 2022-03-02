//! Linguistic typology, macro-family, word-order, and endonym metadata across all
//! 14 launch languages and 3 reserved unseen writing-system trajectories.

use serde::{Deserialize, Serialize};

use crate::registry::{LanguageId, ScriptCode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanguageFamily {
    Romance,
    Germanic,
    Slavic,
    Turkic,
    Semitic,
    IndoAryan,
    Hellenic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CanonicalWordOrder {
    Svo,
    Sov,
    Vso,
    FlexibleSvo,
}

#[derive(Debug, Clone, Serialize)]
pub struct TypologyMetadata {
    pub language_id: &'static str,
    pub endonym: &'static str,
    pub family: LanguageFamily,
    pub word_order: CanonicalWordOrder,
    pub script: ScriptCode,
    pub has_grammatical_gender: bool,
    pub has_case_inflection: bool,
    pub morphological_richness_tier: u8, // 1=analytic .. 3=fusional/agglutinative
}

/// Returns detailed typological and linguistic metadata for any launch or unseen language ID.
pub fn typology_metadata(lang: &LanguageId) -> Option<TypologyMetadata> {
    Some(match lang.0.as_str() {
        "eng_Latn" => TypologyMetadata {
            language_id: "eng_Latn",
            endonym: "English",
            family: LanguageFamily::Germanic,
            word_order: CanonicalWordOrder::Svo,
            script: ScriptCode::Latn,
            has_grammatical_gender: false,
            has_case_inflection: false,
            morphological_richness_tier: 1,
        },
        "spa_Latn" => TypologyMetadata {
            language_id: "spa_Latn",
            endonym: "Español",
            family: LanguageFamily::Romance,
            word_order: CanonicalWordOrder::Svo,
            script: ScriptCode::Latn,
            has_grammatical_gender: true,
            has_case_inflection: false,
            morphological_richness_tier: 2,
        },
        "fra_Latn" => TypologyMetadata {
            language_id: "fra_Latn",
            endonym: "Français",
            family: LanguageFamily::Romance,
            word_order: CanonicalWordOrder::Svo,
            script: ScriptCode::Latn,
            has_grammatical_gender: true,
            has_case_inflection: false,
            morphological_richness_tier: 2,
        },
        "deu_Latn" => TypologyMetadata {
            language_id: "deu_Latn",
            endonym: "Deutsch",
            family: LanguageFamily::Germanic,
            word_order: CanonicalWordOrder::FlexibleSvo,
            script: ScriptCode::Latn,
            has_grammatical_gender: true,
            has_case_inflection: true,
            morphological_richness_tier: 3,
        },
        "por_Latn" => TypologyMetadata {
            language_id: "por_Latn",
            endonym: "Português",
            family: LanguageFamily::Romance,
            word_order: CanonicalWordOrder::Svo,
            script: ScriptCode::Latn,
            has_grammatical_gender: true,
            has_case_inflection: false,
            morphological_richness_tier: 2,
        },
        "ita_Latn" => TypologyMetadata {
            language_id: "ita_Latn",
            endonym: "Italiano",
            family: LanguageFamily::Romance,
            word_order: CanonicalWordOrder::Svo,
            script: ScriptCode::Latn,
            has_grammatical_gender: true,
            has_case_inflection: false,
            morphological_richness_tier: 2,
        },
        "nld_Latn" => TypologyMetadata {
            language_id: "nld_Latn",
            endonym: "Nederlands",
            family: LanguageFamily::Germanic,
            word_order: CanonicalWordOrder::FlexibleSvo,
            script: ScriptCode::Latn,
            has_grammatical_gender: true,
            has_case_inflection: false,
            morphological_richness_tier: 2,
        },
        "pol_Latn" => TypologyMetadata {
            language_id: "pol_Latn",
            endonym: "Polski",
            family: LanguageFamily::Slavic,
            word_order: CanonicalWordOrder::FlexibleSvo,
            script: ScriptCode::Latn,
            has_grammatical_gender: true,
            has_case_inflection: true,
            morphological_richness_tier: 3,
        },
        "tur_Latn" => TypologyMetadata {
            language_id: "tur_Latn",
            endonym: "Türkçe",
            family: LanguageFamily::Turkic,
            word_order: CanonicalWordOrder::Sov,
            script: ScriptCode::Latn,
            has_grammatical_gender: false,
            has_case_inflection: true,
            morphological_richness_tier: 3,
        },
        "rus_Cyrl" => TypologyMetadata {
            language_id: "rus_Cyrl",
            endonym: "Русский",
            family: LanguageFamily::Slavic,
            word_order: CanonicalWordOrder::FlexibleSvo,
            script: ScriptCode::Cyrl,
            has_grammatical_gender: true,
            has_case_inflection: true,
            morphological_richness_tier: 3,
        },
        "ukr_Cyrl" => TypologyMetadata {
            language_id: "ukr_Cyrl",
            endonym: "Українська",
            family: LanguageFamily::Slavic,
            word_order: CanonicalWordOrder::FlexibleSvo,
            script: ScriptCode::Cyrl,
            has_grammatical_gender: true,
            has_case_inflection: true,
            morphological_richness_tier: 3,
        },
        "arb_Arab" => TypologyMetadata {
            language_id: "arb_Arab",
            endonym: "العربية",
            family: LanguageFamily::Semitic,
            word_order: CanonicalWordOrder::Vso,
            script: ScriptCode::Arab,
            has_grammatical_gender: true,
            has_case_inflection: true,
            morphological_richness_tier: 3,
        },
        "hin_Deva" => TypologyMetadata {
            language_id: "hin_Deva",
            endonym: "हिन्दी",
            family: LanguageFamily::IndoAryan,
            word_order: CanonicalWordOrder::Sov,
            script: ScriptCode::Deva,
            has_grammatical_gender: true,
            has_case_inflection: true,
            morphological_richness_tier: 2,
        },
        "ell_Grek" => TypologyMetadata {
            language_id: "ell_Grek",
            endonym: "Ελληνικά",
            family: LanguageFamily::Hellenic,
            word_order: CanonicalWordOrder::FlexibleSvo,
            script: ScriptCode::Grek,
            has_grammatical_gender: true,
            has_case_inflection: true,
            morphological_richness_tier: 3,
        },
        "urd_Arab" => TypologyMetadata {
            language_id: "urd_Arab",
            endonym: "اردو",
            family: LanguageFamily::IndoAryan,
            word_order: CanonicalWordOrder::Sov,
            script: ScriptCode::Arab,
            has_grammatical_gender: true,
            has_case_inflection: true,
            morphological_richness_tier: 2,
        },
        "bel_Cyrl" => TypologyMetadata {
            language_id: "bel_Cyrl",
            endonym: "Беларуская",
            family: LanguageFamily::Slavic,
            word_order: CanonicalWordOrder::FlexibleSvo,
            script: ScriptCode::Cyrl,
            has_grammatical_gender: true,
            has_case_inflection: true,
            morphological_richness_tier: 3,
        },
        "ben_Beng" => TypologyMetadata {
            language_id: "ben_Beng",
            endonym: "বাংলা",
            family: LanguageFamily::IndoAryan,
            word_order: CanonicalWordOrder::Sov,
            script: ScriptCode::Beng,
            has_grammatical_gender: false,
            has_case_inflection: true,
            morphological_richness_tier: 2,
        },
        _ => return None,
    })
}

/// Computes typological transfer distance (`0.0` same family & word order .. `1.0` maximally distant).
pub fn typological_distance(src: &LanguageId, tgt: &LanguageId) -> f32 {
    let (Some(a), Some(b)) = (typology_metadata(src), typology_metadata(tgt)) else {
        return 1.0;
    };
    let mut dist = 0.0_f32;
    if a.family != b.family {
        dist += 0.45;
    }
    if a.script != b.script {
        dist += 0.25;
    }
    if a.word_order != b.word_order {
        dist += 0.15;
    }
    let tier_diff = (a.morphological_richness_tier as i32 - b.morphological_richness_tier as i32).abs();
    dist += (tier_diff as f32) * 0.075;
    dist.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typological_distance_ranks_romance_closer_than_semitic() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let de = LanguageId::parse("deu_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let ar = LanguageId::parse("arb_Arab").unwrap();

        assert!(typological_distance(&en, &de) < typological_distance(&en, &ar));
        assert!(typological_distance(&en, &fr) < typological_distance(&en, &ar));
        assert_eq!(typology_metadata(&ar).unwrap().endonym, "العربية");
    }
}
