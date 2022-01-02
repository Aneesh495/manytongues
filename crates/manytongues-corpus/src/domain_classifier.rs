//! Multilingual heuristic + weighted cue-lexicon domain classifier for routing
//! and domain-aware dataset curation (`Conversational`, `Encyclopedic`, `ProductNote`,
//! `Technical`, `LegalCompliance`, `General`).

use manytongues_spec::DomainHint;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainClassification {
    pub domain: DomainHint,
    pub confidence: f32,
    pub matched_cues: Vec<String>,
}

const TECHNICAL_CUES: &[&str] = &[
    "api", "latency", "throughput", "shard", "shards", "partitions", "kernel", "compiler",
    "cli", "json", "http", "sql", "schema", "endpoint", "memory", "thread", "cpu", "gpu",
    "docker", "kubernetes", "checkpoint", "tensor", "sha256", "utf-8", "latence", "latenz",
    "задержка", "сервер", "बैंडविड्थ", "کمون",
];

const PRODUCT_NOTE_CUES: &[&str] = &[
    "release note", "v1.", "v2.", "v3.", "enterprise", "tier", "upgrade", "changelog",
    "deprecated", "pricing", "sla", "hotfix", "patch", "roadmap", "novacore",
];

const LEGAL_CUES: &[&str] = &[
    "pursuant", "liability", "indemnify", "warranty", "hereby", "license", "compliance",
    "gdpr", "statute", "arbitration", "jurisdiction", "obligations", "clause", "confidential",
    "responsabilité", "haftung", "responsabilidad",
];

const ENCYCLOPEDIC_CUES: &[&str] = &[
    "century", "founded", "located in", "capital", "population", "species", "empire",
    "dynasty", "wikipedia", "wikimedia", "architecture", "republic", "siècle", "jahrhundert",
    "siglo", "век", "शताब्दी", "قرن",
];

const CONVERSATIONAL_CUES: &[&str] = &[
    "please", "thank you", "thanks", "sorry", "hello", "goodbye", "tomorrow", "yesterday",
    "do you", "how are", "i think", "bonjour", "merci", "hola", "gracias", "danke", "bitte",
    "привет", "спасибо", "مرحبا", "شكرا", "नमस्ते", "धन्यवाद",
];

/// Classifies an arbitrary segment into the best matching `DomainHint` with deterministic
/// weighted cue evidence.
pub fn classify_domain(text: &str) -> DomainClassification {
    let lower = text.to_lowercase();
    let mut best_domain = DomainHint::General;
    let mut best_score = 0.0_f32;
    let mut best_cues: Vec<String> = Vec::new();

    let buckets: &[(DomainHint, &[&str], f32)] = &[
        (DomainHint::ProductNote, PRODUCT_NOTE_CUES, 1.35),
        (DomainHint::Technical, TECHNICAL_CUES, 1.15),
        (DomainHint::LegalCompliance, LEGAL_CUES, 1.25),
        (DomainHint::Encyclopedic, ENCYCLOPEDIC_CUES, 1.05),
        (DomainHint::Conversational, CONVERSATIONAL_CUES, 1.0),
    ];

    for &(domain, cues, weight) in buckets {
        let mut hits = Vec::new();
        for &cue in cues {
            if lower.contains(cue) {
                hits.push(cue.to_string());
            }
        }
        // Structural signals boost Technical & ProductNote
        let mut bonus = 0.0_f32;
        if domain == DomainHint::Technical && (text.contains("```") || text.contains("--") || text.contains('/')) {
            bonus += 0.6;
        }
        if domain == DomainHint::ProductNote && (text.contains('%') || text.contains('@') || text.contains('€')) {
            bonus += 0.5;
        }
        let score = (hits.len() as f32) * weight + bonus;
        if score > best_score {
            best_score = score;
            best_domain = domain;
            best_cues = hits;
        }
    }

    if best_score < 0.9 {
        return DomainClassification {
            domain: DomainHint::General,
            confidence: 0.55,
            matched_cues: Vec::new(),
        };
    }

    let confidence = (0.55 + best_score * 0.11).clamp(0.55, 0.97);
    DomainClassification {
        domain: best_domain,
        confidence,
        matched_cues: best_cues,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_distinct_domains_cleanly() {
        let prod = classify_domain("NovaCore v2.4 reduces inference latency by 34.5% across 12 shards; contact ops@novacore.io for €490 enterprise tiers.");
        assert!(matches!(prod.domain, DomainHint::ProductNote | DomainHint::Technical));
        assert!(prod.confidence > 0.70);

        let legal = classify_domain("Pursuant to clause 4.2, liability and warranty obligations remain subject to local jurisdiction.");
        assert_eq!(legal.domain, DomainHint::LegalCompliance);

        let conv = classify_domain("Hello! How are you doing tomorrow? Thank you very much.");
        assert_eq!(conv.domain, DomainHint::Conversational);
    }
}
