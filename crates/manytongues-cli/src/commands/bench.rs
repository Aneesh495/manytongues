//! Controlled runtime latency, throughput, and KV-arena benchmark subcommand.

use std::fs;
use std::path::PathBuf;
use std::time::Instant;

use manytongues_eval::summarize_latency;
use manytongues_eval::EvaluatedExample;
use manytongues_infer::{estimate_model_memory, KvArenaTracker, ArenaConfig, TranslationEngine};
use manytongues_spec::{
    DomainHint, LanguageId, Result, RouteMode, RouteStatus, StyleHint, TranslationRequest,
};

pub fn run_bench_command(
    engine: &TranslationEngine,
    iterations: usize,
    out: Option<PathBuf>,
) -> Result<()> {
    let probes = vec![
        ("eng_Latn", "spa_Latn", "Short telemetry check 42 ms."),
        ("deu_Latn", "fra_Latn", "NovaCore v2.4 senkt die Latenz um 34.5% auf 12 Shards mit striktem Budget."),
        ("eng_Latn", "rus_Cyrl", "Verify 256-bit SHA-256 checksums across all 4 weight shards before serving traffic."),
        ("eng_Latn", "hin_Deva", "System throughput reached 1200 tokens per second across 14 active languages."),
        ("eng_Latn", "arb_Arab", "All 14 languages share 1 subword vocabulary with 99.8% byte-fallback coverage."),
    ];

    let mut examples = Vec::new();
    let mut arena = KvArenaTracker::new(ArenaConfig::default());
    let mem = estimate_model_memory(&engine.model);

    for iter in 0..iterations.max(1) {
        for (idx, &(s, t, txt)) in probes.iter().enumerate() {
            let kv_bytes = KvArenaTracker::estimate_request_bytes(
                engine.model.decoder_layers.len(),
                48,
                engine.model.header.config.d_model,
                engine.config.runtime.beam_size,
            );
            arena.reserve(kv_bytes)?;
            let req = TranslationRequest {
                text: txt.to_string(),
                source_lang: Some(s.to_string()),
                target_lang: t.to_string(),
                style: StyleHint::Technical,
                domain: DomainHint::Technical,
                route_mode: RouteMode::Auto,
                transliteration_policy: None,
                glossary: vec![],
                protected_brands: vec!["NovaCore".to_string()],
                carryover_context: vec![],
            };
            let t0 = Instant::now();
            let res = engine.translate(&req)?;
            let dt = t0.elapsed().as_secs_f64() * 1000.0;
            arena.release(kv_bytes);

            examples.push(EvaluatedExample {
                id: format!("bench-{iter}-{idx}"),
                source_lang: LanguageId(s.to_string()),
                target_lang: LanguageId(t.to_string()),
                source_text: txt.to_string(),
                hypothesis_text: res.translation,
                reference_text: txt.to_string(),
                status: RouteStatus::ValidatedDirect,
                confidence: res.confidence,
                is_pivot: res.route.is_pivot,
                latency_ms: dt,
            });
        }
    }

    let lat = summarize_latency(&examples);
    let report = serde_json::json!({
        "model_id": engine.model.header.model_id,
        "memory_footprint": mem,
        "kv_arena_stats": arena.stats(),
        "latency": lat,
    });
    let text = serde_json::to_string_pretty(&report).unwrap();
    if let Some(p) = out {
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).ok();
        }
        fs::write(p, &text).ok();
    }
    println!("{text}");
    Ok(())
}
