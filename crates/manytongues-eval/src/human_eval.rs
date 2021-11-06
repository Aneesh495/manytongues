//! Bilingual human review worksheet generator and Cohen's Kappa agreement scorer
//! covering literal vs natural errors across stratified language/domain samples.

use std::collections::BTreeMap;

use manytongues_spec::LanguageId;
use serde::{Deserialize, Serialize};

use crate::taxonomy::{classify_error_modes, ErrorMode};
use crate::verifier::EvaluatedExample;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FluencyRating {
    Natural,
    LiteralAcceptable,
    AwkwardCalque,
    Mistranslated,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewWorksheetItem {
    pub item_id: String,
    pub source_lang: LanguageId,
    pub target_lang: LanguageId,
    pub source_text: String,
    pub hypothesis_text: String,
    pub reference_text: String,
    pub auto_detected_modes: Vec<ErrorMode>,
    pub suggested_rating: FluencyRating,
    pub reviewer_rating: Option<FluencyRating>,
    pub reviewer_notes: Option<String>,
}

/// Generates a stratified bilingual error review worksheet from evaluated test rows.
pub fn generate_review_worksheet(
    examples: &[EvaluatedExample],
    max_per_pair: usize,
) -> Vec<ReviewWorksheetItem> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut items = Vec::new();

    for ex in examples {
        let pk = format!("{}->{}", ex.source_lang, ex.target_lang);
        let entry = counts.entry(pk).or_insert(0);
        if *entry >= max_per_pair {
            continue;
        }
        *entry += 1;

        let chrf = crate::metrics::compute_chrf_pp(&[(
            ex.hypothesis_text.clone(),
            ex.reference_text.clone(),
        )]);
        let tax = classify_error_modes(
            &ex.source_lang,
            &ex.target_lang,
            &ex.source_text,
            &ex.hypothesis_text,
            &ex.reference_text,
            chrf,
            &[],
        );

        let suggested_rating = if chrf >= 70.0 && tax.modes.is_empty() {
            FluencyRating::Natural
        } else if chrf >= 45.0 {
            FluencyRating::LiteralAcceptable
        } else if chrf >= 25.0 {
            FluencyRating::AwkwardCalque
        } else {
            FluencyRating::Mistranslated
        };

        items.push(ReviewWorksheetItem {
            item_id: ex.id.clone(),
            source_lang: ex.source_lang.clone(),
            target_lang: ex.target_lang.clone(),
            source_text: ex.source_text.clone(),
            hypothesis_text: ex.hypothesis_text.clone(),
            reference_text: ex.reference_text.clone(),
            auto_detected_modes: tax.modes,
            suggested_rating,
            reviewer_rating: None,
            reviewer_notes: None,
        });
    }
    items
}

/// Computes Cohen's Kappa inter-annotator agreement across two categorical label slices.
pub fn cohens_kappa(rater_a: &[FluencyRating], rater_b: &[FluencyRating]) -> f64 {
    let n = rater_a.len().min(rater_b.len());
    if n == 0 {
        return 0.0;
    }
    let mut agree = 0usize;
    let mut counts_a: BTreeMap<FluencyRating, usize> = BTreeMap::new();
    let mut counts_b: BTreeMap<FluencyRating, usize> = BTreeMap::new();
    for i in 0..n {
        if rater_a[i] == rater_b[i] {
            agree += 1;
        }
        *counts_a.entry(rater_a[i]).or_insert(0) += 1;
        *counts_b.entry(rater_b[i]).or_insert(0) += 1;
    }
    let p_o = agree as f64 / n as f64;
    let mut p_e = 0.0f64;
    for cat in [
        FluencyRating::Natural,
        FluencyRating::LiteralAcceptable,
        FluencyRating::AwkwardCalque,
        FluencyRating::Mistranslated,
    ] {
        let fa = counts_a.get(&cat).copied().unwrap_or(0) as f64 / n as f64;
        let fb = counts_b.get(&cat).copied().unwrap_or(0) as f64 / n as f64;
        p_e += fa * fb;
    }
    if (1.0 - p_e).abs() < 1e-9 {
        1.0
    } else {
        (p_o - p_e) / (1.0 - p_e)
    }
}
