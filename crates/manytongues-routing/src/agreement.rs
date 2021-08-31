//! Contextual agreement and register consistency tracker across document carryover windows.

use manytongues_spec::{LanguageId, StyleHint};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegisterPolarity {
    Formal,
    Informal,
    Neutral,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgreementAudit {
    pub expected_register: RegisterPolarity,
    pub observed_register: RegisterPolarity,
    pub consistent: bool,
    pub notes: Vec<String>,
}

/// Inspects translated segments against requested `StyleHint` and prior carryover register
/// to flag T-V pronoun drift (`tu/vous`, `du/Sie`, `tú/usted`, `ты/вы`).
pub fn audit_contextual_agreement(
    tgt_lang: &LanguageId,
    style: StyleHint,
    segment_texts: &[String],
) -> AgreementAudit {
    let expected = match style {
        StyleHint::Formal => RegisterPolarity::Formal,
        StyleHint::Informal => RegisterPolarity::Informal,
        _ => RegisterPolarity::Neutral,
    };

    let mut formal_hits = 0usize;
    let mut informal_hits = 0usize;

    for seg in segment_texts {
        let low = seg.to_lowercase();
        let words: Vec<&str> = low
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        match tgt_lang.iso639_3() {
            "fra" => {
                formal_hits += words.iter().filter(|&&w| matches!(w, "vous" | "votre" | "vos")).count();
                informal_hits += words.iter().filter(|&&w| matches!(w, "tu" | "ton" | "ta" | "tes")).count();
            }
            "deu" => {
                formal_hits += seg.split_whitespace().filter(|w| w.starts_with("Sie") || w.starts_with("Ihnen") || w.starts_with("Ihr")).count();
                informal_hits += words.iter().filter(|&&w| matches!(w, "du" | "dich" | "dir" | "dein")).count();
            }
            "spa" => {
                formal_hits += words.iter().filter(|&&w| matches!(w, "usted" | "ustedes")).count();
                informal_hits += words.iter().filter(|&&w| matches!(w, "tú" | "tu" | "contigo")).count();
            }
            "rus" => {
                formal_hits += words.iter().filter(|&&w| matches!(w, "вы" | "вам" | "вас" | "ваш")).count();
                informal_hits += words.iter().filter(|&&w| matches!(w, "ты" | "тебе" | "тебя" | "твой")).count();
            }
            _ => {}
        }
    }

    let observed = if formal_hits > 0 && informal_hits == 0 {
        RegisterPolarity::Formal
    } else if informal_hits > 0 && formal_hits == 0 {
        RegisterPolarity::Informal
    } else {
        RegisterPolarity::Neutral
    };

    let mut notes = Vec::new();
    let mut consistent = true;
    if formal_hits > 0 && informal_hits > 0 {
        consistent = false;
        notes.push(format!(
            "Mixed T-V register across document ({formal_hits} formal vs {informal_hits} informal)"
        ));
    }
    if expected != RegisterPolarity::Neutral && observed != RegisterPolarity::Neutral && expected != observed {
        consistent = false;
        notes.push(format!(
            "Register mismatch: expected {expected:?}, observed {observed:?}"
        ));
    }

    AgreementAudit {
        expected_register: expected,
        observed_register: observed,
        consistent,
        notes,
    }
}
