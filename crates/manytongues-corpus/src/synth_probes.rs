//! Deterministic diagnostic probe fixture generator emitting paired multilingual
//! sentences testing numeric preservation, code-switching, false-friend traps, and bidi.

use manytongues_spec::LanguageId;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticProbeCase {
    pub probe_id: String,
    pub category: String,
    pub source_lang: LanguageId,
    pub target_lang: LanguageId,
    pub source_text: String,
    pub protected_brands: Vec<String>,
    pub expected_preserved_tokens: Vec<String>,
    pub description: String,
}

/// Generates a rich deterministic multi-script diagnostic probe pack covering numeric units,
/// code-switching, protected entities, bidi runs, and false friends.
pub fn generate_eval_probe_pack() -> Vec<DiagnosticProbeCase> {
    let en = LanguageId("eng_Latn".to_string());
    let fr = LanguageId("fra_Latn".to_string());
    let es = LanguageId("spa_Latn".to_string());
    let de = LanguageId("deu_Latn".to_string());
    let ru = LanguageId("rus_Cyrl".to_string());
    let ar = LanguageId("arb_Arab".to_string());
    let hi = LanguageId("hin_Deva".to_string());
    let el = LanguageId("ell_Grek".to_string());
    let ur = LanguageId("urd_Arab".to_string());

    vec![
        DiagnosticProbeCase {
            probe_id: "PROBE-CS-PRODUCT-EN-FR".to_string(),
            category: "code_switch_product_note".to_string(),
            source_lang: en.clone(),
            target_lang: fr.clone(),
            source_text: "NovaCore v2.4 reduces inference latency by 34.5% across 12 shards; note that latency budget remains strict (परिवर्तनशील नहीं). Contact ops@novacore.io for €490 enterprise tiers.".to_string(),
            protected_brands: vec!["NovaCore".into()],
            expected_preserved_tokens: vec!["NovaCore".into(), "34.5%".into(), "12".into(), "ops@novacore.io".into(), "€490".into()],
            description: "Code-switched product note with Latin/Devanagari inline clause and currency".to_string(),
        },
        DiagnosticProbeCase {
            probe_id: "PROBE-FF-EN-ES".to_string(),
            category: "false_friend".to_string(),
            source_lang: en.clone(),
            target_lang: es.clone(),
            source_text: "Actually, the library API is not embarrassed by 99.9% uptime.".to_string(),
            protected_brands: vec![],
            expected_preserved_tokens: vec!["99.9%".into()],
            description: "Three English->Spanish false friends (actually, library, embarrassed)".to_string(),
        },
        DiagnosticProbeCase {
            probe_id: "PROBE-NUM-EN-DE".to_string(),
            category: "numeric_precision".to_string(),
            source_lang: en.clone(),
            target_lang: de,
            source_text: "Memory ceiling stayed at 256 MB while throughput reached 1,450 req/s on 8 workers.".to_string(),
            protected_brands: vec![],
            expected_preserved_tokens: vec!["256".into(), "1,450".into(), "8".into()],
            description: "Comma thousands and unit spacing transfer into German".to_string(),
        },
        DiagnosticProbeCase {
            probe_id: "PROBE-CYRL-EN-RU".to_string(),
            category: "cross_script_cyrl".to_string(),
            source_lang: en.clone(),
            target_lang: ru.clone(),
            source_text: "NovaCore Node-07 processed 4,096 batches in 18.2 ms.".to_string(),
            protected_brands: vec!["NovaCore".into()],
            expected_preserved_tokens: vec!["NovaCore".into(), "4,096".into(), "18.2".into()],
            description: "Protected brand + hyphenated ID + decimal latency to Cyrillic".to_string(),
        },
        DiagnosticProbeCase {
            probe_id: "PROBE-BIDI-EN-AR".to_string(),
            category: "rtl_bidi_isolation".to_string(),
            source_lang: en.clone(),
            target_lang: ar,
            source_text: "Check https://docs.novacore.io/v2 before 2026-12-31 across 4 clusters.".to_string(),
            protected_brands: vec!["NovaCore".into()],
            expected_preserved_tokens: vec!["https://docs.novacore.io/v2".into(), "2026-12-31".into(), "4".into()],
            description: "RTL Arabic segment isolating LTR URL and ISO date".to_string(),
        },
        DiagnosticProbeCase {
            probe_id: "PROBE-DEVA-EN-HI".to_string(),
            category: "cross_script_deva".to_string(),
            source_lang: en.clone(),
            target_lang: hi,
            source_text: "Enterprise support costs €490 for 12 shards with 24/7 SLA.".to_string(),
            protected_brands: vec![],
            expected_preserved_tokens: vec!["€490".into(), "12".into()],
            description: "Currency and shard counts into Devanagari with danda normalization".to_string(),
        },
        DiagnosticProbeCase {
            probe_id: "PROBE-PIVOT-FR-RU".to_string(),
            category: "pivot_vs_direct".to_string(),
            source_lang: fr,
            target_lang: ru,
            source_text: "La partition numéro 3 conserve un taux de réussite de 98.4%.".to_string(),
            protected_brands: vec![],
            expected_preserved_tokens: vec!["3".into(), "98.4%".into()],
            description: "Romance-to-Cyrillic direct vs pivot comparison probe".to_string(),
        },
        DiagnosticProbeCase {
            probe_id: "PROBE-GREK-EN-EL".to_string(),
            category: "cross_script_grek".to_string(),
            source_lang: en.clone(),
            target_lang: el,
            source_text: "Does latency stay under 40 ms across 6 regions?".to_string(),
            protected_brands: vec![],
            expected_preserved_tokens: vec!["40".into(), "6".into()],
            description: "Greek erotimatiko semicolon question convention".to_string(),
        },
        DiagnosticProbeCase {
            probe_id: "PROBE-UNSEEN-EN-UR".to_string(),
            category: "unseen_safety_gate".to_string(),
            source_lang: en,
            target_lang: ur,
            source_text: "Latency dropped by 15% across 4 nodes.".to_string(),
            protected_brands: vec![],
            expected_preserved_tokens: vec!["15%".into(), "4".into()],
            description: "Reserved unseen Urdu target must cap confidence <= 0.45".to_string(),
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_multi_category_diagnostic_probes() {
        let pack = generate_eval_probe_pack();
        assert_eq!(pack.len(), 9);
        assert!(pack.iter().any(|p| p.category == "code_switch_product_note"));
        assert!(pack.iter().any(|p| p.category == "unseen_safety_gate"));
    }
}
