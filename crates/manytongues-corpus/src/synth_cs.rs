//! Deterministic code-switch and numeric-preservation regression probe synthesizer.

use manytongues_spec::{DomainHint, LanguageId};

use crate::io::ParallelRecord;

/// Generates controlled multi-script product notes and technical regression probes
/// containing exact quantities, currencies, protected brands, URLs, and code-switched segments.
pub fn generate_code_switch_probe_suite() -> Vec<ParallelRecord> {
    let cases = [
        (
            "cs-probe-1",
            "deu_Latn",
            "fra_Latn",
            "NovaCore v2.4 senkt die Latenz um 34.5% auf 12 Shards (परिवर्तनशील नहीं).",
            "NovaCore v2.4 réduit la latence de 34.5% sur 12 partitions (परिवर्तनशील नहीं).",
        ),
        (
            "cs-probe-2",
            "eng_Latn",
            "spa_Latn",
            "Deploy 16 replicas of NovaCore within a 45 ms latency budget via https://docs.novacore.io.",
            "Despliega 16 réplicas de NovaCore dentro de un presupuesto de latencia de 45 ms vía https://docs.novacore.io.",
        ),
        (
            "cs-probe-3",
            "eng_Latn",
            "rus_Cyrl",
            "Contact ops@novacore.io for €490 enterprise tiers across 4 clusters.",
            "Свяжитесь с ops@novacore.io для корпоративных тарифов €490 на 4 кластерах.",
        ),
        (
            "cs-probe-4",
            "eng_Latn",
            "hin_Deva",
            "NovaCore throughput reached 1200 tokens/s with 0.05% error rate.",
            "NovaCore थ्रूपुट 0.05% त्रुटि दर के साथ 1200 टोकन/सेकंड तक पहुंच गया।",
        ),
        (
            "cs-probe-5",
            "eng_Latn",
            "arb_Arab",
            "Version 3.10 exports 320 segments in TMX 1.4b format.",
            "الإصدار 3.10 يصدر 320 مقطعًا بتنسيق TMX 1.4b.",
        ),
    ];

    cases
        .into_iter()
        .map(|(id, sl, tl, s, t)| ParallelRecord {
            id: id.to_string(),
            corpus_id: "manytongues_synthetic_fixture".to_string(),
            license: "MIT".to_string(),
            domain: DomainHint::ProductNote,
            source_lang: LanguageId(sl.to_string()),
            target_lang: LanguageId(tl.to_string()),
            source_text: s.to_string(),
            target_text: t.to_string(),
            doc_id: Some(id.to_string()),
            segment_index: 0,
            is_back_translated: false,
        })
        .collect()
}
