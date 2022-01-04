//! Structured human- and machine-readable route explanation builder summarizing
//! hop selection, confidence ceilings, pivot error propagation, and alternative paths.

use manytongues_spec::{ResourceTrajectory, RouteStatus};
use serde::{Deserialize, Serialize};

use crate::error_prop::{estimate_pivot_degradation, PivotErrorEstimate};
use crate::graph::RouteDecision;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteExplanation {
    pub summary: String,
    pub hop_chain: String,
    pub status: RouteStatus,
    pub effective_confidence_cap: f32,
    pub pivot_penalty: Option<PivotErrorEstimate>,
    pub has_alternative_route: bool,
    pub alternative_hop_chain: Option<String>,
    pub warnings: Vec<String>,
}

/// Builds a transparent, UI-ready explanation for a `RouteDecision`.
pub fn explain_route_decision(decision: &RouteDecision) -> RouteExplanation {
    let primary = &decision.primary;
    let hop_chain = primary
        .hops
        .iter()
        .map(|h| h.0.as_str())
        .collect::<Vec<_>>()
        .join(" -> ");

    let mut warnings = Vec::new();
    let pivot_penalty = if primary.is_pivot && primary.hops.len() >= 3 {
        let est = estimate_pivot_degradation(
            &primary.hops,
            &[decision.estimated_confidence_cap, decision.estimated_confidence_cap],
            0.90,
            ResourceTrajectory::MediumResource,
            ResourceTrajectory::MediumResource,
        );
        warnings.push(format!(
            "Multi-hop pivot via {} applies {:.2}x error risk (expected -{:.1} chrF drift)",
            primary.pivot_language.as_ref().map(|p| p.0.as_str()).unwrap_or("eng_Latn"),
            est.compound_error_probability,
            est.expected_chrf_drop
        ));
        Some(est)
    } else {
        None
    };

    if !primary.status.is_validated() {
        warnings.push(format!(
            "Route {:?} is capped at confidence {:.2}; treat output with review caution.",
            primary.status, decision.estimated_confidence_cap
        ));
    }

    let alternative_hop_chain = decision.pivot_alternative.as_ref().map(|alt| {
        alt.hops
            .iter()
            .map(|h| h.0.as_str())
            .collect::<Vec<_>>()
            .join(" -> ")
    });

    let summary = format!(
        "Selected {} route [{}] (status {:?}, cap {:.2}). {}",
        if primary.is_pivot { "pivot" } else { "direct" },
        hop_chain,
        primary.status,
        decision.estimated_confidence_cap,
        primary.rationale
    );

    RouteExplanation {
        summary,
        hop_chain,
        status: primary.status,
        effective_confidence_cap: decision.estimated_confidence_cap,
        pivot_penalty,
        has_alternative_route: alternative_hop_chain.is_some(),
        alternative_hop_chain,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph::RoutingGraph;
    use manytongues_spec::{LanguageId, LanguageRegistry, RouteMode, RuntimeConfig};

    #[test]
    fn explains_direct_vs_pivot_and_unseen_warnings() {
        let reg = LanguageRegistry::launch_default();
        let graph = RoutingGraph::default_launch_graph(&reg);
        let cfg = RuntimeConfig::default();

        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let ru = LanguageId::parse("rus_Cyrl").unwrap();
        let ur = LanguageId::parse("urd_Arab").unwrap();

        let direct = graph
            .plan_route(&en, &fr, RouteMode::CompareDirectAndPivot, &reg, &cfg)
            .unwrap();
        let direct_exp = explain_route_decision(&direct);
        assert!(direct_exp.has_alternative_route);
        assert!(direct_exp.warnings.is_empty());

        let pivot = graph
            .plan_route(&fr, &ru, RouteMode::PivotOnly, &reg, &cfg)
            .unwrap();
        let pivot_exp = explain_route_decision(&pivot);
        assert!(pivot_exp.pivot_penalty.is_some());
        assert!(!pivot_exp.warnings.is_empty());

        let unseen = graph
            .plan_route(&en, &ur, RouteMode::Auto, &reg, &cfg)
            .unwrap();
        let unseen_exp = explain_route_decision(&unseen);
        assert!(unseen_exp.effective_confidence_cap <= 0.45);
        assert!(!unseen_exp.warnings.is_empty());

        let unseen_beng = LanguageId::parse("ben_Beng").unwrap();
        let unseen_direct =
            graph.plan_route(&en, &unseen_beng, RouteMode::DirectOnly, &reg, &cfg);
        assert!(unseen_direct.is_err());
    }
}
