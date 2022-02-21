//! Built-in domain-specific default terminology banks (`ProductNote`, `Technical`,
//! `LegalCompliance`) and deterministic user-glossary override merging.

use std::collections::HashSet;

use manytongues_spec::{DomainHint, GlossaryRule, LanguageId};

fn make_rule(
    id: &str,
    src: &str,
    tgt: &str,
    sl: &LanguageId,
    tl: &LanguageId,
    brand: bool,
) -> GlossaryRule {
    GlossaryRule {
        id: id.to_string(),
        source_term: src.to_string(),
        target_term: tgt.to_string(),
        source_lang: Some(sl.clone()),
        target_lang: Some(tl.clone()),
        case_sensitive: brand,
        protected_brand: brand,
        notes: Some("default_domain_bank".to_string()),
    }
}

/// Returns curated starter terminology constraints for `(domain, src_lang -> tgt_lang)`
/// covering product notes, distributed systems telemetry, and compliance notices.
pub fn default_domain_glossary(
    domain: DomainHint,
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
) -> Vec<GlossaryRule> {
    if src_lang.iso639_3() != "eng" {
        return Vec::new();
    }
    match (domain, tgt_lang.iso639_3()) {
        (DomainHint::ProductNote | DomainHint::Technical, "fra") => vec![
            make_rule("dom_fr_1", "latency budget", "budget de latence", src_lang, tgt_lang, false),
            make_rule("dom_fr_2", "shards", "partitions", src_lang, tgt_lang, false),
            make_rule("dom_fr_3", "inference latency", "latence d'inférence", src_lang, tgt_lang, false),
            make_rule("dom_fr_4", "enterprise tiers", "offres entreprise", src_lang, tgt_lang, false),
        ],
        (DomainHint::ProductNote | DomainHint::Technical, "spa") => vec![
            make_rule("dom_es_1", "latency budget", "presupuesto de latencia", src_lang, tgt_lang, false),
            make_rule("dom_es_2", "shards", "particiones", src_lang, tgt_lang, false),
            make_rule("dom_es_3", "enterprise tiers", "planes empresariales", src_lang, tgt_lang, false),
        ],
        (DomainHint::ProductNote | DomainHint::Technical, "deu") => vec![
            make_rule("dom_de_1", "latency budget", "Latenzbudget", src_lang, tgt_lang, false),
            make_rule("dom_de_2", "shards", "Partitionen", src_lang, tgt_lang, false),
            make_rule("dom_de_3", "throughput", "Durchsatz", src_lang, tgt_lang, false),
        ],
        (DomainHint::LegalCompliance, "fra") => vec![
            make_rule("leg_fr_1", "liability", "responsabilité", src_lang, tgt_lang, false),
            make_rule("leg_fr_2", "warranty", "garantie", src_lang, tgt_lang, false),
        ],
        _ => Vec::new(),
    }
}

/// Merges user-supplied glossary rules with built-in domain rules, letting explicit user
/// definitions always win when `(source_term, source_lang, target_lang)` collide.
pub fn merge_glossaries_prefer_user(
    user_rules: &[GlossaryRule],
    domain_defaults: &[GlossaryRule],
) -> Vec<GlossaryRule> {
    let mut merged = user_rules.to_vec();
    let mut seen: HashSet<(String, String, String)> = user_rules
        .iter()
        .map(|r| {
            (
                r.source_term.trim().to_lowercase(),
                r.source_lang.as_ref().map(|l| l.0.clone()).unwrap_or_default(),
                r.target_lang.as_ref().map(|l| l.0.clone()).unwrap_or_default(),
            )
        })
        .collect();

    for d in domain_defaults {
        let key = (
            d.source_term.trim().to_lowercase(),
            d.source_lang.as_ref().map(|l| l.0.clone()).unwrap_or_default(),
            d.target_lang.as_ref().map(|l| l.0.clone()).unwrap_or_default(),
        );
        if seen.insert(key) {
            merged.push(d.clone());
        }
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_domain_glossary_while_preferring_user_overrides() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let defaults = default_domain_glossary(DomainHint::ProductNote, &en, &fr);
        assert!(defaults.len() >= 4);

        let custom = vec![make_rule("u1", "shards", "fragments", &en, &fr, false)];
        let merged = merge_glossaries_prefer_user(&custom, &defaults);
        let shard_rule = merged
            .iter()
            .find(|r| r.source_term.eq_ignore_ascii_case("shards"))
            .unwrap();
        assert_eq!(shard_rule.target_term, "fragments");
    }
}
