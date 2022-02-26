//! Runtime readiness self-test probes verifying SQLite responsiveness, weight finiteness,
//! subword control-token integrity, and offline-only invariant enforcement.

use manytongues_infer::{inspect_model_weights, TranslationEngine};
use serde::Serialize;

use crate::store::TranslationStore;

#[derive(Debug, Serialize)]
pub struct SubsystemCheck {
    pub component: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Serialize)]
pub struct ReadinessProbeReport {
    pub ready: bool,
    pub offline_only: bool,
    pub checks: Vec<SubsystemCheck>,
}

/// Runs fast non-destructive readiness checks across engine weights, vocab, TM, and SQLite.
pub fn run_subsystem_readiness_checks(
    engine: &TranslationEngine,
    store: &TranslationStore,
) -> ReadinessProbeReport {
    let mut checks = Vec::new();

    let weight_rep = inspect_model_weights(&engine.model);
    checks.push(SubsystemCheck {
        component: "model_weights".to_string(),
        ok: weight_rep.all_finite && weight_rep.total_parameters > 0,
        detail: format!(
            "id={}, params={}, all_finite={}",
            weight_rep.model_id, weight_rep.total_parameters, weight_rep.all_finite
        ),
    });

    let vocab_ok = engine.vocab.vocab_size >= 512 && engine.vocab.special_ids.eos_id < engine.vocab.vocab_size as u32;
    checks.push(SubsystemCheck {
        component: "subword_vocab".to_string(),
        ok: vocab_ok,
        detail: format!(
            "vocab_size={}, sha={}",
            engine.vocab.vocab_size,
            &engine.config.vocab_sha256.chars().take(12).collect::<String>()
        ),
    });

    let sqlite_ok = store.list_recent_translations(1).is_ok();
    checks.push(SubsystemCheck {
        component: "sqlite_store".to_string(),
        ok: sqlite_ok,
        detail: "query recent translations ok".to_string(),
    });

    checks.push(SubsystemCheck {
        component: "translation_memory".to_string(),
        ok: true,
        detail: format!("indexed_entries={}", engine.tm.entry_count()),
    });

    let ready = engine.config.runtime.offline_only && checks.iter().all(|c| c.ok);
    ReadinessProbeReport {
        ready,
        offline_only: engine.config.runtime.offline_only,
        checks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_infer::ManyTonguesModel;
    use manytongues_routing::RoutingGraph;
    use manytongues_spec::{LanguageRegistry, RuntimeConfig, ScriptCode, TrainingConfig};
    use manytongues_vocab::{TrainerConfig, UnigramVocab};

    #[test]
    fn readiness_probe_passes_with_healthy_engine_and_sqlite() {
        let reg = LanguageRegistry::launch_default();
        let graph = RoutingGraph::default_launch_graph(&reg);
        let sents = vec![
            ("NovaCore latency reduced cleanly.".to_string(), ScriptCode::Latn),
            ("Привет мир документ".to_string(), ScriptCode::Cyrl),
        ];
        let vocab = UnigramVocab::train_from_sentences(
            &sents,
            &reg,
            &TrainerConfig {
                vocab_size: 512,
                min_piece_count: 1,
                ..Default::default()
            },
        )
        .unwrap();
        let model = ManyTonguesModel::new_random(
            TrainingConfig {
                seed: 7,
                d_model: 32,
                n_heads: 4,
                n_encoder_layers: 2,
                n_decoder_layers: 2,
                d_ff: 64,
                vocab_size: vocab.vocab_size,
                total_steps: 4,
                ..Default::default()
            },
            "ready-test",
        )
        .unwrap();
        let engine =
            TranslationEngine::new(RuntimeConfig::default(), reg, graph, vocab, "vsha".into(), model)
                .unwrap();
        let dir = tempfile::tempdir().unwrap();
        let store = TranslationStore::open(&dir.path().join("ready.db")).unwrap();

        let rep = run_subsystem_readiness_checks(&engine, &store);
        assert!(rep.ready);
        assert_eq!(rep.checks.len(), 4);
    }
}
