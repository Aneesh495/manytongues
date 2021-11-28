//! Cross-script orthographic and diacritic well-formedness audit for generated targets.

use manytongues_spec::{LanguageId, ScriptCode};
use manytongues_unicode::profile_scripts;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrthographyAudit {
    pub target_lang: LanguageId,
    pub script_purity: f64,
    pub has_stray_combining_prefix: bool,
    pub has_mixed_script_leakage: bool,
    pub notes: Vec<String>,
}

/// Checks generated target text for stray combining marks, unexpected source script leakage,
/// and Devanagari/Arabic structural well-formedness.
pub fn audit_target_orthography(text: &str, target_lang: &LanguageId) -> OrthographyAudit {
    let expected_sc = target_lang.script();
    let prof = profile_scripts(text);
    let purity = if prof.total_letters == 0 {
        1.0
    } else {
        prof.counts.get(&expected_sc).copied().unwrap_or(0) as f64 / prof.total_letters as f64
    };

    let mut notes = Vec::new();
    let stray_prefix = text.trim_start().chars().next().map(is_combining_or_matra).unwrap_or(false);
    if stray_prefix {
        notes.push("Target begins with an orphaned combining mark or vowel matra".to_string());
    }

    let mixed_leak = expected_sc != ScriptCode::Latn
        && prof.counts.get(&ScriptCode::Latn).copied().unwrap_or(0) > 4
        && purity < 0.75;
    if mixed_leak {
        notes.push(format!(
            "Target {} contains unexpected Latin script leakage (purity {:.2})",
            target_lang, purity
        ));
    }

    OrthographyAudit {
        target_lang: target_lang.clone(),
        script_purity: purity,
        has_stray_combining_prefix: stray_prefix,
        has_mixed_script_leakage: mixed_leak,
        notes,
    }
}

fn is_combining_or_matra(ch: char) -> bool {
    let cp = ch as u32;
    (0x0300..=0x036F).contains(&cp)
        || (0x064B..=0x065F).contains(&cp)
        || (0x093E..=0x094D).contains(&cp)
}
