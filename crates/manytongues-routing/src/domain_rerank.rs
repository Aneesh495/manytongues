//! Domain-conditioned scoring adjustments checking whether candidate translations
//! satisfy requested domain terminology, structural code spans, and formal conventions.

use manytongues_spec::DomainHint;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainAlignmentScore {
    pub requested_domain: DomainHint,
    pub score: f64,
    pub matched_signals: Vec<String>,
    pub violations: Vec<String>,
}

/// Evaluates whether `candidate` preserves domain-specific structural tokens (emails/URLs/markdown/percentages)
/// expected relative to `source` under `domain`.
pub fn score_domain_alignment(
    source: &str,
    candidate: &str,
    domain: DomainHint,
) -> DomainAlignmentScore {
    let mut score = 0.85_f64;
    let mut matched_signals = Vec::new();
    let mut violations = Vec::new();

    if source.contains('%') {
        if candidate.contains('%') {
            score += 0.05;
            matched_signals.push("percentage_sign_retained".to_string());
        } else {
            score -= 0.25;
            violations.push("percentage_sign_dropped".to_string());
        }
    }

    if source.contains('@') {
        if candidate.contains('@') {
            score += 0.05;
            matched_signals.push("email_handle_retained".to_string());
        } else {
            score -= 0.30;
            violations.push("email_handle_dropped".to_string());
        }
    }

    if matches!(domain, DomainHint::Technical | DomainHint::ProductNote) && source.contains('`') {
        let src_ticks = source.matches('`').count();
        let cand_ticks = candidate.matches('`').count();
        if src_ticks == cand_ticks {
            score += 0.05;
            matched_signals.push("inline_code_ticks_matched".to_string());
        } else {
            score -= 0.20;
            violations.push("inline_code_delimiters_unbalanced".to_string());
        }
    }

    if matches!(domain, DomainHint::LegalCompliance) && source.chars().any(|c| c == '§') {
        if candidate.contains('§') {
            matched_signals.push("section_marker_retained".to_string());
        } else {
            score -= 0.15;
            violations.push("legal_section_symbol_dropped".to_string());
        }
    }

    DomainAlignmentScore {
        requested_domain: domain,
        score: score.clamp(0.0, 1.0),
        matched_signals,
        violations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_technical_and_product_note_structural_signals() {
        let good = score_domain_alignment(
            "Run `manytongues serve` with ops@novacore.io (34.5%).",
            "Exécutez `manytongues serve` via ops@novacore.io (34.5%).",
            DomainHint::ProductNote,
        );
        assert!(good.violations.is_empty());
        assert!(good.score >= 0.95);

        let bad = score_domain_alignment(
            "Email ops@novacore.io for 34.5% savings.",
            "Écrivez au support.",
            DomainHint::ProductNote,
        );
        assert_eq!(bad.violations.len(), 2);
        assert!(bad.score < 0.5);
    }
}
