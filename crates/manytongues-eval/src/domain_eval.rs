//! Domain-, script-, and routing-stratified quality evaluation report
//! summarizing held-out BLEU-4, chrF++, numeric integrity, and confidence calibration.

use std::collections::BTreeMap;

use manytongues_spec::DomainHint;
use serde::{Deserialize, Serialize};

use crate::metrics::{compute_chrf_pp, compute_corpus_bleu, compute_numeric_preservation};
use crate::verifier::EvaluatedExample;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainBucketSummary {
    pub bucket_label: String,
    pub sample_count: usize,
    pub bleu4: f64,
    pub chrf_pp: f64,
    pub numeric_preservation: f64,
    pub mean_confidence: f64,
    pub mean_latency_ms: f64,
    pub pivot_fraction: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainEvalReport {
    pub total_examples: usize,
    pub by_script_pair: Vec<DomainBucketSummary>,
    pub direct_vs_pivot: Vec<DomainBucketSummary>,
    pub overall_chrf_pp: f64,
    pub overall_numeric_preservation: f64,
}

fn summarize_bucket(label: String, items: &[&EvaluatedExample]) -> DomainBucketSummary {
    let hyp_ref: Vec<(String, String)> = items
        .iter()
        .map(|e| (e.hypothesis_text.clone(), e.reference_text.clone()))
        .collect();
    let src_hyp: Vec<(String, String)> = items
        .iter()
        .map(|e| (e.source_text.clone(), e.hypothesis_text.clone()))
        .collect();

    let n = items.len().max(1) as f64;
    let mean_confidence = items.iter().map(|e| f64::from(e.confidence)).sum::<f64>() / n;
    let mean_latency_ms = items.iter().map(|e| e.latency_ms).sum::<f64>() / n;
    let pivot_fraction = items.iter().filter(|e| e.is_pivot).count() as f64 / n;

    DomainBucketSummary {
        bucket_label: label,
        sample_count: items.len(),
        bleu4: compute_corpus_bleu(&hyp_ref),
        chrf_pp: compute_chrf_pp(&hyp_ref),
        numeric_preservation: compute_numeric_preservation(&src_hyp),
        mean_confidence,
        mean_latency_ms,
        pivot_fraction,
    }
}

/// Evaluates held-out examples stratified by script transfer path (e.g. `Latn->Cyrl`)
/// and direct vs pivot routing topology.
pub fn compute_domain_and_script_eval(examples: &[EvaluatedExample]) -> DomainEvalReport {
    let mut script_groups: BTreeMap<String, Vec<&EvaluatedExample>> = BTreeMap::new();
    let mut route_groups: BTreeMap<String, Vec<&EvaluatedExample>> = BTreeMap::new();

    for ex in examples {
        let sk = format!(
            "{:?}->{:?}",
            ex.source_lang.script(),
            ex.target_lang.script()
        );
        script_groups.entry(sk).or_default().push(ex);

        let rk = if ex.is_pivot {
            "pivot_via_hub".to_string()
        } else {
            "direct_route".to_string()
        };
        route_groups.entry(rk).or_default().push(ex);
    }

    let by_script_pair = script_groups
        .into_iter()
        .map(|(k, v)| summarize_bucket(k, &v))
        .collect();
    let direct_vs_pivot = route_groups
        .into_iter()
        .map(|(k, v)| summarize_bucket(k, &v))
        .collect();

    let all_refs: Vec<&EvaluatedExample> = examples.iter().collect();
    let overall = summarize_bucket("overall".to_string(), &all_refs);

    DomainEvalReport {
        total_examples: examples.len(),
        by_script_pair,
        direct_vs_pivot,
        overall_chrf_pp: overall.chrf_pp,
        overall_numeric_preservation: overall.numeric_preservation,
    }
}

/// Helper assigning canonical target bucket names per `DomainHint`.
pub fn canonical_domain_label(domain: DomainHint) -> &'static str {
    match domain {
        DomainHint::General => "general",
        DomainHint::Conversational => "conversational",
        DomainHint::Encyclopedic => "encyclopedic",
        DomainHint::Technical => "technical",
        DomainHint::ProductNote => "product_note",
        DomainHint::LegalCompliance => "legal_compliance",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::{LanguageId, RouteStatus};

    #[test]
    fn stratifies_metrics_by_script_pair_and_route() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let ru = LanguageId::parse("rus_Cyrl").unwrap();

        let examples = vec![
            EvaluatedExample {
                id: "1".to_string(),
                source_lang: en.clone(),
                target_lang: fr.clone(),
                source_text: "Latency dropped 20%".to_string(),
                hypothesis_text: "La latence a baissé de 20%".to_string(),
                reference_text: "La latence a baissé de 20%".to_string(),
                status: RouteStatus::ValidatedDirect,
                confidence: 0.88,
                is_pivot: false,
                latency_ms: 8.5,
            },
            EvaluatedExample {
                id: "2".to_string(),
                source_lang: fr,
                target_lang: ru,
                source_text: "12 partitions".to_string(),
                hypothesis_text: "12 разделов".to_string(),
                reference_text: "12 разделов".to_string(),
                status: RouteStatus::ValidatedPivot,
                confidence: 0.78,
                is_pivot: true,
                latency_ms: 17.2,
            },
        ];

        let report = compute_domain_and_script_eval(&examples);
        assert_eq!(report.total_examples, 2);
        assert_eq!(report.by_script_pair.len(), 2);
        assert_eq!(report.direct_vs_pivot.len(), 2);
        assert!((report.overall_numeric_preservation - 1.0).abs() < 1e-6);
    }
}
