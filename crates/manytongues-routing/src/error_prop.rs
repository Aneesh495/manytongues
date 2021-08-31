//! Pivot error propagation modeling distinguishing multi-hop compound uncertainty
//! from validated direct translation across script and morphological boundaries.

use manytongues_spec::{LanguageId, ResourceTrajectory, ScriptCode};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PivotErrorEstimate {
    pub hops: Vec<LanguageId>,
    pub direct_baseline_confidence: f32,
    pub propagated_confidence: f32,
    pub expected_chrf_drop: f32,
    pub compound_error_probability: f32,
    pub risk_factors: Vec<String>,
}

/// Estimates expected quality degradation and error compounding when routing `src -> pivot -> tgt`
/// instead of a validated direct edge.
pub fn estimate_pivot_degradation(
    hops: &[LanguageId],
    hop_confidences: &[f32],
    hop_decay: f32,
    src_traj: ResourceTrajectory,
    tgt_traj: ResourceTrajectory,
) -> PivotErrorEstimate {
    let mut risk_factors = Vec::new();
    let mut compound_ok = 1.0f32;
    for &c in hop_confidences {
        compound_ok *= c.clamp(0.05, 0.99);
    }

    let num_hops = hops.len().saturating_sub(1).max(1);
    let mut penalty = 0.0f32;
    if num_hops > 1 {
        penalty += 0.08 * ((num_hops - 1) as f32);
        risk_factors.push(format!(
            "{}-hop pivot compounds intermediate lexical ambiguity",
            num_hops
        ));
    }

    if let (Some(src), Some(tgt)) = (hops.first(), hops.last()) {
        if src.script() != tgt.script() {
            penalty += 0.05;
            risk_factors.push(format!(
                "Cross-script transition ({} -> {}) increases transliteration/entity drift risk",
                src.script(),
                tgt.script()
            ));
        }
        // Rich morphology languages pivoting through analytic English lose inflectional clues
        if is_rich_inflection(src.iso639_3()) && is_rich_inflection(tgt.iso639_3()) {
            if hops.get(1).map(|h| h.iso639_3() == "eng").unwrap_or(false) {
                penalty += 0.07;
                risk_factors.push(
                    "Analytic pivot (eng_Latn) drops gender/case markers needed by target morphology"
                        .to_string(),
                );
            }
        }
    }

    if matches!(
        src_traj,
        ResourceTrajectory::LowResource | ResourceTrajectory::ReservedUnseen
    ) || matches!(
        tgt_traj,
        ResourceTrajectory::LowResource | ResourceTrajectory::ReservedUnseen
    ) {
        penalty += 0.06;
        risk_factors.push("Low-resource trajectory increases pivot bottleneck variance".to_string());
    }

    let propagated = (compound_ok * hop_decay.powi((num_hops as i32) - 1) - penalty).clamp(0.05, 0.92);
    let expected_chrf_drop = (penalty * 65.0 + ((num_hops - 1) as f32) * 3.5).max(0.0);

    PivotErrorEstimate {
        hops: hops.to_vec(),
        direct_baseline_confidence: hop_confidences.first().copied().unwrap_or(0.8),
        propagated_confidence: propagated,
        expected_chrf_drop,
        compound_error_probability: (1.0 - propagated).clamp(0.0, 1.0),
        risk_factors,
    }
}

fn is_rich_inflection(iso3: &str) -> bool {
    matches!(
        iso3,
        "spa" | "fra" | "deu" | "por" | "rus" | "ukr" | "bul" | "arb" | "hin" | "mar" | "ell"
    )
}

/// Estimates script-pair structural distance factor `[0.0, 1.0]`.
pub fn script_distance_factor(a: ScriptCode, b: ScriptCode) -> f32 {
    if a == b {
        0.0
    } else if a.direction() != b.direction() {
        0.85
    } else {
        0.55
    }
}
