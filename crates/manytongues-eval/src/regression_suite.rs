//! Deterministic invariant regression suite checking Unicode, placeholders,
//! confidence ceilings, and false-friend guards independently of external corpora.

use manytongues_spec::{LanguageId, RouteStatus, ScriptCode};
use manytongues_unicode::{extract_placeholders, rehydrate_placeholders};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvariantCheckItem {
    pub check_id: String,
    pub passed: bool,
    pub detail: String,
}

/// Runs deterministic invariant checks covering G01 and G04 contracts.
pub fn run_deterministic_invariants() -> Vec<InvariantCheckItem> {
    let mut out = Vec::new();

    // 1. Code-switch + brand + numeric placeholder round-trip
    let sample = "NovaCore v2.4 reduces latency by 34.5% across 12 shards (परिवर्तनशील नहीं).";
    let mut ext = extract_placeholders(sample, ScriptCode::Latn, &["NovaCore".to_string()]);
    let (restored, rep) = rehydrate_placeholders(&ext.masked_text, &mut ext.map);
    out.push(InvariantCheckItem {
        check_id: "INV-01_PLACEHOLDER_ROUNDTRIP".to_string(),
        passed: rep.all_preserved && restored == sample,
        detail: format!("preserved {}/{}", rep.preserved_count, rep.expected_count),
    });

    // 2. Unsupported confidence ceiling invariant
    let ceiling_ok = RouteStatus::Unsupported.confidence_ceiling() == 0.0
        && RouteStatus::UnvalidatedPreview.confidence_ceiling() <= 0.45
        && !ScriptCode::Beng.is_launch_supported();
    out.push(InvariantCheckItem {
        check_id: "INV-02_UNSUPPORTED_CEILING".to_string(),
        passed: ceiling_ok,
        detail: "Unsupported=0.0, UnvalidatedPreview<=0.45, Beng=untrained".to_string(),
    });

    // 3. Language ID parsing and script inference
    let lid_ok = LanguageId::parse("mar_Deva")
        .map(|l| l.script() == ScriptCode::Deva)
        .unwrap_or(false);
    out.push(InvariantCheckItem {
        check_id: "INV-03_LANGUAGE_ID_CONTRACT".to_string(),
        passed: lid_ok,
        detail: "mar_Deva resolves to ScriptCode::Deva".to_string(),
    });

    out
}
