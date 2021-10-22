//! Bidirectional back-translation quality and round-trip consistency filter.

use manytongues_spec::ScriptCode;
use manytongues_unicode::{
    placeholders::{extract_placeholders, normalize_numeral_digits},
    profile_scripts,
};
use serde::{Deserialize, Serialize};

use crate::align::{filter_parallel_pair, AlignmentConfig, PairFilterOutcome};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackTranslationConfig {
    pub min_round_trip_chrf: f64,
    pub require_numeric_match: bool,
    pub alignment: AlignmentConfig,
}

impl Default for BackTranslationConfig {
    fn default() -> Self {
        Self {
            min_round_trip_chrf: 28.0,
            require_numeric_match: true,
            alignment: AlignmentConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackTranslationVerdict {
    Accepted,
    RejectedAlignment(PairFilterOutcome),
    RejectedNumericDrift,
    RejectedLowRoundTrip,
    RejectedTrivialEcho,
}

/// Validates a synthetic back-translated candidate `(synthetic_src, original_tgt)`
/// with optional round-trip reconstruction `round_trip_tgt`.
pub fn validate_back_translation(
    synthetic_src: &str,
    original_tgt: &str,
    round_trip_tgt: Option<&str>,
    src_script: ScriptCode,
    tgt_script: ScriptCode,
    cfg: &BackTranslationConfig,
) -> BackTranslationVerdict {
    let outcome = filter_parallel_pair(synthetic_src, original_tgt, src_script, tgt_script, &cfg.alignment);
    if outcome != PairFilterOutcome::Accepted {
        return BackTranslationVerdict::RejectedAlignment(outcome);
    }

    if synthetic_src.trim().eq_ignore_ascii_case(original_tgt.trim()) {
        return BackTranslationVerdict::RejectedTrivialEcho;
    }

    if cfg.require_numeric_match {
        let orig_ph = extract_placeholders(original_tgt, tgt_script, &[]);
        let norm_syn = normalize_numeral_digits(synthetic_src);
        for rec in &orig_ph.map.records {
            if !norm_syn.contains(&rec.normalized_value) {
                return BackTranslationVerdict::RejectedNumericDrift;
            }
        }
    }

    // Check synthetic source does not collapse to target script when scripts differ
    if src_script != tgt_script && src_script != ScriptCode::Unknown {
        let sp = profile_scripts(synthetic_src);
        if sp.dominant_script != src_script {
            return BackTranslationVerdict::RejectedAlignment(PairFilterOutcome::RejectedScriptMismatch);
        }
    }

    if let Some(rt) = round_trip_tgt {
        let score = char_ngram_fscore(rt, original_tgt);
        if score < cfg.min_round_trip_chrf {
            return BackTranslationVerdict::RejectedLowRoundTrip;
        }
    }

    BackTranslationVerdict::Accepted
}

fn char_ngram_fscore(a: &str, b: &str) -> f64 {
    let ca: Vec<char> = a.chars().filter(|c| !c.is_whitespace()).collect();
    let cb: Vec<char> = b.chars().filter(|c| !c.is_whitespace()).collect();
    if ca.len() < 3 || cb.len() < 3 {
        return if a.trim() == b.trim() { 100.0 } else { 0.0 };
    }
    let mut ga = std::collections::BTreeMap::<String, usize>::new();
    let mut gb = std::collections::BTreeMap::<String, usize>::new();
    for w in ca.windows(3) {
        *ga.entry(w.iter().collect()).or_insert(0) += 1;
    }
    for w in cb.windows(3) {
        *gb.entry(w.iter().collect()).or_insert(0) += 1;
    }
    let mut ov = 0usize;
    for (k, v) in &ga {
        if let Some(v2) = gb.get(k) {
            ov += (*v).min(*v2);
        }
    }
    let p = ov as f64 / ca.windows(3).len().max(1) as f64;
    let r = ov as f64 / cb.windows(3).len().max(1) as f64;
    let denom = 4.0 * p + r;
    if denom > 0.0 {
        100.0 * 5.0 * p * r / denom
    } else {
        0.0
    }
}
