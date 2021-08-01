use manytongues_infer::{
    load_mtw_file, save_mtw_file, ManyTonguesModel, TranslationEngine, TranslationMemory,
};
use manytongues_routing::RoutingGraph;
use manytongues_spec::{
    DomainHint, ErrorCode, GlossaryRule, LanguageId, LanguageRegistry, RouteMode, RouteStatus,
    RuntimeConfig, ScriptCode, StyleHint, TrainingConfig, TranslationRequest,
};
use manytongues_vocab::{TrainerConfig, UnigramVocab};
use tempfile::tempdir;

fn tiny_vocab_and_model() -> (UnigramVocab, ManyTonguesModel) {
    let reg = LanguageRegistry::launch_default();
    let corpus = vec![
        ("hello world model test 42 latency budget routing".to_string(), ScriptCode::Latn),
        ("hola mundo prueba modelo 42 presupuesto latencia enrutamiento".to_string(), ScriptCode::Latn),
        ("bonjour monde test modele 42 budget latence routage".to_string(), ScriptCode::Latn),
        ("hallo welt modell prufung 42 durchsatz speicher grenzen".to_string(), ScriptCode::Latn),
        ("ola mundo teste modelo 42 latencia memoria pacotes".to_string(), ScriptCode::Latn),
        ("привет мир модель тест 42 задержка память маршруты".to_string(), ScriptCode::Cyrl),
        ("नमस्ते दुनिया मॉडल परीक्षण 42 विलंबता स्मृति मार्ग".to_string(), ScriptCode::Deva),
        ("مرحبا بالعالم نموذج اختبار 42 زمن التوجيه الذاكرة".to_string(), ScriptCode::Arab),
    ];
    let vocab = UnigramVocab::train_from_sentences(
        &corpus,
        &reg,
        &TrainerConfig {
            vocab_size: 700,
            min_piece_count: 1,
            ..Default::default()
        },
    )
    .unwrap();
    let tcfg = TrainingConfig {
        seed: 17,
        d_model: 32,
        n_heads: 4,
        n_encoder_layers: 2,
        n_decoder_layers: 2,
        d_ff: 64,
        vocab_size: vocab.vocab_size,
        total_steps: 10,
        ..Default::default()
    };
    let model = ManyTonguesModel::new_random(tcfg, "manytongues-test-tiny").unwrap();
    (vocab, model)
}

#[test]
fn mtw_save_load_and_tamper_rejection() {
    let (_vocab, model) = tiny_vocab_and_model();
    let dir = tempdir().unwrap();
    let path = dir.path().join("model.mtw");
    let sha = save_mtw_file(&model, &path).unwrap();
    let loaded = load_mtw_file(&path).unwrap();
    assert_eq!(loaded.model_sha256, sha);
    assert_eq!(loaded.shared_embed.len(), model.shared_embed.len());

    // Flip last byte to verify payload SHA-256 check rejects tampered weights
    let mut raw = std::fs::read(&path).unwrap();
    let last = raw.len() - 1;
    raw[last] ^= 0xFF;
    std::fs::write(&path, raw).unwrap();
    let err = load_mtw_file(&path).expect_err("must reject corrupted mtw payload");
    assert_eq!(err.code, ErrorCode::ArtifactChecksumMismatch);
}

#[test]
fn translation_engine_executes_compare_direct_and_pivot_with_streaming_and_tm() {
    let reg = LanguageRegistry::launch_default();
    let graph = RoutingGraph::default_launch_graph(&reg);
    let (vocab, model) = tiny_vocab_and_model();
    let mut runtime = RuntimeConfig::default();
    runtime.beam_size = 2;
    runtime.max_decode_tokens = 12;

    let mut engine = TranslationEngine::new(
        runtime,
        reg,
        graph,
        vocab,
        "test-vocab-sha".to_string(),
        model,
    )
    .unwrap();

    engine.tm.insert(
        &LanguageId("deu_Latn".to_string()),
        &LanguageId("fra_Latn".to_string()),
        "⟦BRAND:0⟧ ⟦TERM:0⟧ ⟦UNIT:1⟧.",
        "⟦BRAND:0⟧ ⟦TERM:0⟧ ⟦UNIT:1⟧.",
    );

    let req = TranslationRequest {
        text: "NovaCore startet 12.5%.".to_string(),
        source_lang: Some("deu_Latn".to_string()),
        target_lang: "fra_Latn".to_string(),
        style: StyleHint::Technical,
        domain: DomainHint::ProductNote,
        route_mode: RouteMode::CompareDirectAndPivot,
        transliteration_policy: None,
        glossary: vec![GlossaryRule {
            id: "g1".to_string(),
            source_term: "startet".to_string(),
            target_term: "lance".to_string(),
            source_lang: Some(LanguageId("deu_Latn".to_string())),
            target_lang: Some(LanguageId("fra_Latn".to_string())),
            case_sensitive: false,
            protected_brand: false,
            notes: None,
        }],
        protected_brands: vec!["NovaCore".to_string()],
        carryover_context: vec![],
    };

    let mut stream_events = 0usize;
    let res = engine
        .translate_with_stream(&req, Some(|_delta| {
            stream_events += 1;
        }))
        .unwrap();

    assert!(stream_events > 0);
    assert_eq!(res.status, RouteStatus::ValidatedDirect);
    assert!(res.translation.contains("NovaCore"));
    assert!(res.translation.contains("12.5%"));
    assert!(res.translation.contains("lance"));
    assert!(res.pivot_comparison.is_some());
    assert!(res.pivot_comparison.as_ref().unwrap().route.is_pivot);
}

#[test]
fn retrieval_tm_ranks_closest_match() {
    let mut tm = TranslationMemory::default();
    let en = LanguageId("eng_Latn".to_string());
    let es = LanguageId("spa_Latn".to_string());
    tm.insert(&en, &es, "Server latency increased yesterday.", "La latencia del servidor aumento ayer.");
    tm.insert(&en, &es, "Apples grow on mountain trees.", "Las manzanas crecen en arboles de montana.");
    let hit = tm.query(&en, &es, "Server latency increased today.").unwrap();
    assert!(hit.target_text.contains("latencia"));
    assert!(hit.similarity > 0.5);
}
