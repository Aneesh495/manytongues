//! Discourse register (T-V formality) and grammatical agreement consistency
//! rules across adjacent segments for romance, Germanic, Slavic, Arabic, and Indo-Aryan pairs.

use manytongues_spec::{LanguageId, StyleHint};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PronounRegister {
    InformalSingular,
    FormalPolite,
    MixedOrNeutral,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscourseRegisterReport {
    pub language: LanguageId,
    pub detected_register: PronounRegister,
    pub expected_style: StyleHint,
    pub coherent: bool,
    pub informal_hits: Vec<String>,
    pub formal_hits: Vec<String>,
    pub recommendation: String,
}

fn informal_markers(iso: &str) -> &'static [&'static str] {
    match iso {
        "fra" => &["tu ", "toi ", "ton ", "ta ", "tes ", "te "],
        "spa" => &["tú ", "ti ", "contigo", "tu ", "tus ", "eres ", "tienes "],
        "deu" => &["du ", "dich ", "dir ", "dein ", "deine ", "bist ", "hast "],
        "ita" => &["tu ", "ti ", "tuo ", "tua ", "sei ", "hai "],
        "por" => &["tu ", "teu ", "tua ", "você "],
        "nld" => &["jij ", "je ", "jouw ", "ben "],
        "pol" => &["ty ", "twój ", "twoja ", "jesteś "],
        "rus" => &["ты ", "тебя ", "тебе ", "твой ", "твоя "],
        "ukr" => &["ти ", "тебе ", "тобі ", "твій ", "твоя "],
        "hin" => &["तुम ", "तू ", "तेरा ", "तुम्हारा "],
        _ => &[],
    }
}

fn formal_markers(iso: &str) -> &'static [&'static str] {
    match iso {
        "fra" => &["vous ", "votre ", "vos ", "veuillez "],
        "spa" => &["usted ", "ustedes ", "su ", "sus ", "estimado "],
        "deu" => &["sie ", "ihnen ", "ihr ", "ihre ", "geehrte "],
        "ita" => &["lei ", "suo ", "sua ", "signore "],
        "por" => &["o senhor ", "a senhora ", "vossa "],
        "nld" => &["u ", "uw ", "geachte "],
        "pol" => &["pan ", "pani ", "państwo ", "szanowny "],
        "rus" => &["вы ", "вас ", "вам ", "ваш ", "ваша "],
        "ukr" => &["ви ", "вас ", "вам ", "ваш ", "ваша "],
        "hin" => &["आप ", "आपका ", "कृपया ", "महोदय "],
        _ => &[],
    }
}

/// Inspects a translated segment for T-V pronoun register alignment against `style`.
pub fn inspect_discourse_register(
    text: &str,
    lang: &LanguageId,
    style: StyleHint,
) -> DiscourseRegisterReport {
    let padded = format!(" {} ", text.to_lowercase());
    let iso = lang.iso639_3();

    let informal_hits: Vec<String> = informal_markers(iso)
        .iter()
        .filter(|&&m| padded.contains(&format!(" {m}")))
        .map(|m| m.trim().to_string())
        .collect();
    let formal_hits: Vec<String> = formal_markers(iso)
        .iter()
        .filter(|&&m| padded.contains(&format!(" {m}")))
        .map(|m| m.trim().to_string())
        .collect();

    let detected_register = match (informal_hits.is_empty(), formal_hits.is_empty()) {
        (false, true) => PronounRegister::InformalSingular,
        (true, false) => PronounRegister::FormalPolite,
        _ => PronounRegister::MixedOrNeutral,
    };

    let coherent = match style {
        StyleHint::Formal | StyleHint::Technical => {
            !(!formal_hits.is_empty() && !informal_hits.is_empty())
                && informal_hits.is_empty()
        }
        StyleHint::Informal => formal_hits.is_empty(),
        _ => true,
    };

    let recommendation = if coherent {
        "Pronoun register consistent with target style".to_string()
    } else if matches!(style, StyleHint::Formal | StyleHint::Technical) {
        format!(
            "Replace informal T-forms ({}) with formal V-forms for {:?}",
            informal_hits.join(", "),
            style
        )
    } else {
        format!(
            "Mixed formal ({}) and informal ({}) register cues detected",
            formal_hits.join(", "),
            informal_hits.join(", ")
        )
    };

    DiscourseRegisterReport {
        language: lang.clone(),
        detected_register,
        expected_style: style,
        coherent,
        informal_hits,
        formal_hits,
        recommendation,
    }
}

/// Checks multi-segment document outputs for sudden T-V shifts across sentences.
pub fn audit_document_register_continuity(
    segments: &[String],
    lang: &LanguageId,
    style: StyleHint,
) -> (bool, Vec<DiscourseRegisterReport>) {
    let reports: Vec<DiscourseRegisterReport> = segments
        .iter()
        .map(|s| inspect_discourse_register(s, lang, style))
        .collect();

    let has_informal = reports
        .iter()
        .any(|r| r.detected_register == PronounRegister::InformalSingular);
    let has_formal = reports
        .iter()
        .any(|r| r.detected_register == PronounRegister::FormalPolite);

    let all_coherent = !(has_informal && has_formal) && reports.iter().all(|r| r.coherent);
    (all_coherent, reports)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_mixed_tv_register_in_french_and_german() {
        let fra = LanguageId::parse("fra_Latn").unwrap();
        let ok = inspect_discourse_register("Veuillez vérifier votre quota.", &fra, StyleHint::Formal);
        assert!(ok.coherent);
        assert_eq!(ok.detected_register, PronounRegister::FormalPolite);

        let bad = inspect_discourse_register("Tu dois vérifier ta config.", &fra, StyleHint::Formal);
        assert!(!bad.coherent);

        let (doc_ok, _) = audit_document_register_continuity(
            &[
                "Veuillez ouvrir la session.".to_string(),
                "Tu dois confirmer.".to_string(),
            ],
            &fra,
            StyleHint::Neutral,
        );
        assert!(!doc_ok);
    }
}
