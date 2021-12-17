//! Multi-signal abstention gate rejecting low-margin, OOD-script, or degenerate inputs.

use manytongues_spec::{LanguageId, RouteStatus};
use manytongues_unicode::profile_scripts;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AbstentionDecision {
    pub should_abstain: bool,
    pub recommended_status: RouteStatus,
    pub adjusted_confidence: f32,
    pub reasons: Vec<String>,
}

/// Evaluates whether a translation request or output should abstain or downgrade status.
pub fn evaluate_abstention(
    source_text: &str,
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
    detect_conf: f32,
    decode_conf: f32,
    proposed_status: RouteStatus,
) -> AbstentionDecision {
    let mut reasons = Vec::new();
    let mut conf = decode_conf.min(proposed_status.confidence_ceiling());
    let mut status = proposed_status;

    if !src_lang.script().is_launch_supported() || !tgt_lang.script().is_launch_supported() {
        reasons.push("Input or target uses an unseen/unsupported writing system".to_string());
        status = RouteStatus::Unsupported;
        conf = 0.0;
    }

    let prof = profile_scripts(source_text);
    if prof.total_letters < 3 {
        reasons.push("Input contains fewer than 3 alphabetic characters".to_string());
        conf = conf.min(0.35);
        if status.is_validated() {
            status = RouteStatus::AbstainedLowConfidence;
        }
    }

    if detect_conf < 0.30 {
        reasons.push(format!("Source language detection margin low ({detect_conf:.2})"));
        conf = conf.min(0.45);
    }

    AbstentionDecision {
        should_abstain: !reasons.is_empty() && status == RouteStatus::AbstainedLowConfidence,
        recommended_status: status,
        adjusted_confidence: conf.min(status.confidence_ceiling()),
        reasons,
    }
}
