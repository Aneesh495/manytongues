//! Domain and style enforcement policy rules governing expansion bounds,
//! code-switch preservation, and literal calque warnings.

use manytongues_spec::{DomainHint, StyleHint};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainPolicyRule {
    pub domain: DomainHint,
    pub max_length_expansion_ratio: f32,
    pub preserve_code_switch_verbatim: bool,
    pub require_strict_numeric_preservation: bool,
    pub min_recommended_confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyComplianceCheck {
    pub passed: bool,
    pub expansion_ratio: f32,
    pub warnings: Vec<String>,
}

/// Returns domain-specific safety and length-ratio policies.
pub fn policy_for_domain(domain: DomainHint, style: StyleHint) -> DomainPolicyRule {
    let mut max_ratio: f32 = match domain {
        DomainHint::General | DomainHint::Conversational => 2.2,
        DomainHint::Encyclopedic => 2.0,
        DomainHint::Technical | DomainHint::ProductNote => 1.85,
        DomainHint::LegalCompliance => 1.65,
    };
    if style == StyleHint::Concise {
        max_ratio = max_ratio.min(1.35);
    }

    DomainPolicyRule {
        domain,
        max_length_expansion_ratio: max_ratio,
        preserve_code_switch_verbatim: matches!(
            domain,
            DomainHint::Technical | DomainHint::ProductNote | DomainHint::LegalCompliance
        ),
        require_strict_numeric_preservation: true,
        min_recommended_confidence: match domain {
            DomainHint::LegalCompliance => 0.70,
            DomainHint::ProductNote | DomainHint::Technical => 0.55,
            _ => 0.45,
        },
    }
}

/// Evaluates translated output against its domain and style policy bounds.
pub fn check_domain_policy(
    source_text: &str,
    target_text: &str,
    confidence: f32,
    domain: DomainHint,
    style: StyleHint,
) -> PolicyComplianceCheck {
    let policy = policy_for_domain(domain, style);
    let src_len = source_text.chars().count().max(1) as f32;
    let tgt_len = target_text.chars().count() as f32;
    let expansion_ratio = tgt_len / src_len;
    let mut warnings = Vec::new();

    if expansion_ratio > policy.max_length_expansion_ratio {
        warnings.push(format!(
            "Target length expansion {:.2}x exceeds {:?}/{:?} cap {:.2}x",
            expansion_ratio, domain, style, policy.max_length_expansion_ratio
        ));
    }
    if confidence < policy.min_recommended_confidence {
        warnings.push(format!(
            "Confidence {:.2} is below recommended {:.2} threshold for {:?} domain",
            confidence, policy.min_recommended_confidence, domain
        ));
    }

    PolicyComplianceCheck {
        passed: warnings.is_empty(),
        expansion_ratio,
        warnings,
    }
}
