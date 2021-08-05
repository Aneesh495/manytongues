use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use manytongues_infer::{ManyTonguesModel, TranslationEngine};
use manytongues_routing::RoutingGraph;
use manytongues_server::{build_router, render_export, AppState, TranslationStore};
use manytongues_spec::{
    ExportFormat, LanguageRegistry, RuntimeConfig, ScriptCode, TrainingConfig,
};
use manytongues_vocab::{TrainerConfig, UnigramVocab};
use tempfile::tempdir;
use tower_http::cors::CorsLayer;

#[tokio::test]
async fn server_store_and_exports_preserve_revision_provenance() {
    let reg = LanguageRegistry::launch_default();
    let graph = RoutingGraph::default_launch_graph(&reg);
    let corpus = vec![
        ("hello world server test 12".to_string(), ScriptCode::Latn),
        ("hola mundo prueba servidor 12".to_string(), ScriptCode::Latn),
        ("привет мир тест сервер 12".to_string(), ScriptCode::Cyrl),
        ("नमस्ते दुनिया सर्वर परीक्षण 12".to_string(), ScriptCode::Deva),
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
    let model = ManyTonguesModel::new_random(
        TrainingConfig {
            d_model: 32,
            n_heads: 4,
            n_encoder_layers: 2,
            n_decoder_layers: 2,
            d_ff: 64,
            vocab_size: vocab.vocab_size,
            total_steps: 10,
            ..Default::default()
        },
        "server-test-model",
    )
    .unwrap();
    let engine = Arc::new(
        TranslationEngine::new(
            RuntimeConfig::default(),
            reg,
            graph,
            vocab,
            "vsha".to_string(),
            model,
        )
        .unwrap(),
    );

    let dir = tempdir().unwrap();
    let store = TranslationStore::open(&dir.path().join("test.db")).unwrap();

    let res = engine
        .translate(&manytongues_spec::TranslationRequest {
            text: "Deploy 12 servers today.".to_string(),
            source_lang: Some("eng_Latn".to_string()),
            target_lang: "spa_Latn".to_string(),
            style: Default::default(),
            domain: Default::default(),
            route_mode: Default::default(),
            transliteration_policy: None,
            glossary: vec![],
            protected_brands: vec![],
            carryover_context: vec![],
        })
        .unwrap();
    store.save_translation(&res).unwrap();

    let revised = store
        .apply_revision(
            &res.request_id,
            0,
            "reviewer_1".to_string(),
            "Despliega 12 servidores hoy.".to_string(),
            Some("Human post-edit".to_string()),
        )
        .unwrap();
    assert_eq!(revised.provenance.revisions.len(), 1);
    assert!(revised.translation.contains("Despliega 12 servidores hoy."));

    let (tmx, mime) = render_export(&revised, ExportFormat::Tmx);
    assert!(mime.contains("xml"));
    assert!(tmx.contains("Despliega 12 servidores hoy."));

    let (md, _) = render_export(&revised, ExportFormat::Markdown);
    assert!(md.contains("Revision Provenance"));

    let _app = build_router(AppState::new(engine, store, None), None);
    let _req_check = Request::builder().uri("/api/v1/health").body(Body::empty()).unwrap();
    let _status_ok = StatusCode::OK;
    let _cors = CorsLayer::permissive();
}
