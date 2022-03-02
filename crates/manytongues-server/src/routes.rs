//! Axum HTTP/SSE endpoints exposing ManyTongues translation, batching, glossaries,
//! revision provenance, capability matrix, and static Web UI serving.

use std::collections::{BTreeMap, HashMap};
use std::convert::Infallible;
use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::Utc;
use futures::stream::Stream;
use manytongues_infer::TranslationEngine;
use manytongues_routing::{detect_language, parse_glossary_json, parse_glossary_tsv_or_csv};
use manytongues_spec::{
    CapabilityCell, CapabilityMatrix, DomainHint, ErrorCode, ExportFormat, GlossaryRule,
    LanguageId, ManyTonguesError, RouteMode, RouteStatus, StyleHint, TranslationRequest,
};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tokio_stream::wrappers::ReceiverStream;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use uuid::Uuid;

use crate::audit_routes::build_server_diagnostics;
use crate::diff_routes::render_matrix_csv;
use crate::export::render_export;
use crate::export_xliff::render_xliff_12;
use crate::glossary_api::{validate_glossary_rules, ValidateGlossaryRequest};
use crate::health_probe::run_subsystem_readiness_checks;
use crate::metrics_prom::render_prometheus_metrics;
use crate::rate_limit::ConcurrencyGuard;
use crate::session_api::summarize_translation_sessions;
use crate::store::{BatchJobRecord, JobStatus, TranslationStore};
use crate::telemetry::ServerTelemetry;

#[derive(Clone)]
pub struct AppState {
    pub engine: Arc<TranslationEngine>,
    pub store: TranslationStore,
    pub matrix: Arc<RwLock<Option<CapabilityMatrix>>>,
    pub active_controls: Arc<RwLock<HashMap<String, JobStatus>>>,
    pub guard: ConcurrencyGuard,
    pub telemetry: ServerTelemetry,
}

impl AppState {
    pub fn new(
        engine: Arc<TranslationEngine>,
        store: TranslationStore,
        matrix: Option<CapabilityMatrix>,
    ) -> Self {
        let max_w = engine.config.runtime.limits.max_concurrent_workers;
        Self {
            engine,
            store,
            matrix: Arc::new(RwLock::new(matrix)),
            active_controls: Arc::new(RwLock::new(HashMap::new())),
            guard: ConcurrencyGuard::new(max_w),
            telemetry: ServerTelemetry::default(),
        }
    }
}

/// Helper converting domain errors into consistent JSON API error payloads.
struct ApiError(ManyTonguesError);

impl From<ManyTonguesError> for ApiError {
    fn from(value: ManyTonguesError) -> Self {
        Self(value)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = StatusCode::from_u16(self.0.code.http_status())
            .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        (status, Json(self.0)).into_response()
    }
}

pub fn build_router(state: AppState, web_dir: Option<PathBuf>) -> Router {
    let api = Router::new()
        .route("/api/v1/health", get(health_handler))
        .route("/api/v1/ready", get(readiness_handler))
        .route("/api/v1/telemetry", get(telemetry_handler))
        .route("/api/v1/diagnostics/live", get(live_diagnostics_handler))
        .route("/metrics", get(prometheus_metrics_handler))
        .route("/api/v1/sessions", get(sessions_handler))
        .route("/api/v1/glossary/validate", post(validate_glossary_handler))
        .route("/api/v1/capabilities", get(capabilities_handler))
        .route("/api/v1/matrix", get(matrix_handler))
        .route("/api/v1/matrix/csv", get(matrix_csv_handler))
        .route("/api/v1/detect", post(detect_handler))
        .route("/api/v1/inspect-script", post(inspect_script_handler))
        .route("/api/v1/diff", post(diff_handler))
        .route("/api/v1/doc/markdown", post(doc_markdown_handler))
        .route("/api/v1/doc/subtitles", post(doc_subtitles_handler))
        .route("/api/v1/translate", post(translate_handler))
        .route("/api/v1/translate/stream", post(translate_stream_handler))
        .route("/api/v1/revise", post(revise_handler))
        .route("/api/v1/glossary/parse", post(parse_glossary_handler))
        .route("/api/v1/batch", post(submit_batch_handler))
        .route("/api/v1/batch/{id}", get(get_batch_handler))
        .route("/api/v1/batch/{id}/pause", post(pause_batch_handler))
        .route("/api/v1/batch/{id}/resume", post(resume_batch_handler))
        .route("/api/v1/batch/{id}/cancel", post(cancel_batch_handler))
        .route("/api/v1/export/{id}", get(export_handler))
        .route("/api/v1/export/{id}/xliff", get(export_xliff_handler))
        .with_state(state)
        .layer(CorsLayer::permissive());

    if let Some(dir) = web_dir
        && dir.exists()
    {
        api.fallback_service(ServeDir::new(dir))
    } else {
        api
    }
}

#[derive(Serialize)]
struct HealthPayload {
    status: &'static str,
    offline_only: bool,
    model_id: String,
    model_sha256: String,
    vocab_sha256: String,
    vocab_size: usize,
    registry_revision: u32,
    tm_entries: usize,
}

async fn health_handler(State(state): State<AppState>) -> Json<HealthPayload> {
    Json(HealthPayload {
        status: "ok",
        offline_only: state.engine.config.runtime.offline_only,
        model_id: state.engine.model.header.model_id.clone(),
        model_sha256: state.engine.model.model_sha256.clone(),
        vocab_sha256: state.engine.config.vocab_sha256.clone(),
        vocab_size: state.engine.vocab.vocab_size,
        registry_revision: state.engine.registry.registry_revision,
        tm_entries: state.engine.tm.entry_count(),
    })
}

async fn telemetry_handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let snap = state.telemetry.snapshot();
    Json(serde_json::json!({
        "telemetry": snap,
        "in_flight_workers": state.guard.in_flight(),
    }))
}

#[derive(Deserialize)]
struct DiffInput {
    original: String,
    edited: String,
}

async fn diff_handler(Json(payload): Json<DiffInput>) -> Json<serde_json::Value> {
    let ops = manytongues_routing::compute_word_diff(&payload.original, &payload.edited);
    let sim = manytongues_routing::normalized_token_similarity(&payload.original, &payload.edited);
    Json(serde_json::json!({
        "similarity": sim,
        "ops": ops,
    }))
}

#[derive(Deserialize)]
struct DocTranslateInput {
    content: String,
    source_lang: Option<String>,
    target_lang: String,
    #[serde(default)]
    style: StyleHint,
    #[serde(default)]
    glossary: Vec<GlossaryRule>,
    #[serde(default)]
    protected_brands: Vec<String>,
}

async fn doc_markdown_handler(
    State(state): State<AppState>,
    Json(payload): Json<DocTranslateInput>,
) -> std::result::Result<Json<serde_json::Value>, ApiError> {
    let engine = state.engine.clone();
    let (translated, blocks) = tokio::task::spawn_blocking(move || {
        crate::doc_routes::translate_markdown_document(
            &engine,
            &payload.content,
            payload.source_lang,
            &payload.target_lang,
            payload.style,
            &payload.glossary,
            &payload.protected_brands,
        )
    })
    .await
    .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Task join: {e}")))??;
    Ok(Json(serde_json::json!({
        "translated_markdown": translated,
        "translated_blocks": blocks,
    })))
}

async fn doc_subtitles_handler(
    State(state): State<AppState>,
    Json(payload): Json<DocTranslateInput>,
) -> std::result::Result<Json<serde_json::Value>, ApiError> {
    let engine = state.engine.clone();
    let (translated, cues) = tokio::task::spawn_blocking(move || {
        crate::doc_routes::translate_subtitle_document(
            &engine,
            &payload.content,
            payload.source_lang,
            &payload.target_lang,
            &payload.glossary,
            &payload.protected_brands,
        )
    })
    .await
    .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Task join: {e}")))??;
    Ok(Json(serde_json::json!({
        "translated_subtitles": translated,
        "translated_cues": cues,
    })))
}

async fn capabilities_handler(State(state): State<AppState>) -> Json<serde_json::Value> {
    let langs: Vec<_> = state.engine.registry.languages.values().cloned().collect();
    let scripts: Vec<_> = state.engine.registry.scripts.values().cloned().collect();
    Json(serde_json::json!({
        "languages": langs,
        "scripts": scripts,
        "styles": ["neutral", "formal", "informal", "technical", "concise"],
        "domains": ["general", "conversational", "encyclopedic", "technical", "product_note", "legal_compliance"],
        "route_modes": ["auto", "direct_only", "pivot_only", "compare_direct_and_pivot"]
    }))
}

async fn matrix_handler(State(state): State<AppState>) -> Json<CapabilityMatrix> {
    if let Some(ref existing) = *state.matrix.read().unwrap() {
        return Json(existing.clone());
    }
    Json(build_live_matrix(&state.engine))
}

fn build_live_matrix(engine: &TranslationEngine) -> CapabilityMatrix {
    let langs: Vec<LanguageId> = engine.registry.languages.keys().map(|k| LanguageId(k.clone())).collect();
    let mut cells = Vec::new();
    let mut summary = BTreeMap::new();

    for src in &langs {
        for tgt in &langs {
            if src == tgt {
                continue;
            }
            let status = match engine.graph.plan_route(
                src,
                tgt,
                RouteMode::Auto,
                &engine.registry,
                &engine.config.runtime,
            ) {
                Ok(dec) => dec.primary.status,
                Err(_) => RouteStatus::Unsupported,
            };
            let key = format!("{status:?}");
            *summary.entry(key).or_insert(0) += 1;

            let edge = engine.graph.get_edge(src, tgt);
            cells.push(CapabilityCell {
                source: src.clone(),
                target: tgt.clone(),
                status,
                hops: if let Some(e) = edge {
                    vec![e.source.clone(), e.target.clone()]
                } else {
                    vec![src.clone(), LanguageId("eng_Latn".to_string()), tgt.clone()]
                },
                train_pairs: edge.map(|e| e.train_pairs).unwrap_or(0),
                eval_sentences: edge.map(|e| e.eval_sentences).unwrap_or(0),
                bleu: None,
                chrf: edge.and_then(|e| e.chrf_score),
                qe_ece: None,
                numeric_preservation: None,
                notes: "Live routing graph estimate".to_string(),
            });
        }
    }

    CapabilityMatrix {
        schema_version: "manytongues.matrix.v1".to_string(),
        generated_at: Utc::now(),
        model_id: engine.model.header.model_id.clone(),
        languages: langs,
        scripts: engine.registry.active_scripts(),
        cells,
        summary,
    }
}

#[derive(Deserialize)]
struct DetectInput {
    text: String,
}

#[derive(Deserialize)]
struct InspectScriptInput {
    text: String,
    #[serde(default)]
    protected_brands: Vec<String>,
}

async fn inspect_script_handler(
    Json(payload): Json<InspectScriptInput>,
) -> std::result::Result<Json<serde_json::Value>, ApiError> {
    if payload.text.trim().is_empty() {
        return Err(ManyTonguesError::new(ErrorCode::EmptyInput, "Text cannot be empty").into());
    }
    let prof = manytongues_unicode::profile_scripts(&payload.text);
    let base_dir = prof.dominant_script.direction();
    let nfc = manytongues_unicode::normalize_text(&payload.text, manytongues_unicode::NormalizationForm::Nfc);
    let nfkc = manytongues_unicode::normalize_text(&payload.text, manytongues_unicode::NormalizationForm::Nfkc);
    let spans = manytongues_unicode::segment_code_switch(
        &payload.text,
        prof.dominant_script,
        &payload.protected_brands,
    );
    let bidi_runs = manytongues_unicode::analyze_bidi_runs(&payload.text, base_dir);
    let confusables = manytongues_unicode::detect_confusables(&payload.text, &payload.protected_brands);
    let translit = manytongues_unicode::transliterate_to_latin(&payload.text, prof.dominant_script);

    Ok(Json(serde_json::json!({
        "nfc": nfc,
        "nfkc": nfkc,
        "dominant_script": prof.dominant_script.as_str(),
        "has_code_switch": prof.has_code_switch,
        "has_rtl": prof.has_rtl,
        "script_counts": prof.counts,
        "spans": spans,
        "bidi_runs": bidi_runs,
        "confusables": confusables,
        "transliterated_latin": translit,
    })))
}

async fn detect_handler(
    State(state): State<AppState>,
    Json(payload): Json<DetectInput>,
) -> std::result::Result<Json<serde_json::Value>, ApiError> {
    if payload.text.trim().is_empty() {
        return Err(ManyTonguesError::new(ErrorCode::EmptyInput, "Text cannot be empty").into());
    }
    let det = detect_language(&payload.text, &state.engine.registry);
    Ok(Json(serde_json::to_value(det).unwrap()))
}

async fn translate_handler(
    State(state): State<AppState>,
    Json(req): Json<TranslationRequest>,
) -> std::result::Result<Json<serde_json::Value>, ApiError> {
    let _permit = state.guard.try_acquire()?;
    let engine = state.engine.clone();
    let res = tokio::task::spawn_blocking(move || engine.translate(&req))
        .await
        .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Task join: {e}")))?;
    match res {
        Ok(val) => {
            state.telemetry.record_success(
                val.detected_source_lang.as_str(),
                val.target_lang.as_str(),
                val.status,
                val.metrics.latency_ms,
            );
            state.store.save_translation(&val)?;
            Ok(Json(serde_json::to_value(val).unwrap()))
        }
        Err(err) => {
            state.telemetry.record_error();
            Err(err.into())
        }
    }
}

async fn translate_stream_handler(
    State(state): State<AppState>,
    Json(req): Json<TranslationRequest>,
) -> Sse<impl Stream<Item = std::result::Result<Event, Infallible>>> {
    let (tx, rx) = mpsc::channel::<std::result::Result<Event, Infallible>>(32);
    let engine = state.engine.clone();
    let store = state.store.clone();

    tokio::task::spawn_blocking(move || {
        let tx_delta = tx.clone();
        let outcome = engine.translate_with_stream(
            &req,
            Some(move |delta| {
                if let Ok(json) = serde_json::to_string(&delta) {
                    let _ = tx_delta.blocking_send(Ok(Event::default().event("delta").data(json)));
                }
            }),
        );
        match outcome {
            Ok(res) => {
                let _ = store.save_translation(&res);
                if let Ok(json) = serde_json::to_string(&res) {
                    let _ = tx.blocking_send(Ok(Event::default().event("complete").data(json)));
                }
            }
            Err(err) => {
                if let Ok(json) = serde_json::to_string(&err) {
                    let _ = tx.blocking_send(Ok(Event::default().event("error").data(json)));
                }
            }
        }
    });

    Sse::new(ReceiverStream::new(rx)).keep_alive(KeepAlive::default())
}

#[derive(Deserialize)]
struct ReviseInput {
    request_id: String,
    segment_index: usize,
    editor: String,
    updated_text: String,
    reason: Option<String>,
}

async fn revise_handler(
    State(state): State<AppState>,
    Json(payload): Json<ReviseInput>,
) -> std::result::Result<Json<serde_json::Value>, ApiError> {
    let updated = state.store.apply_revision(
        &payload.request_id,
        payload.segment_index,
        payload.editor,
        payload.updated_text,
        payload.reason,
    )?;
    Ok(Json(serde_json::to_value(updated).unwrap()))
}

#[derive(Deserialize)]
struct GlossaryParseInput {
    content: String,
    format: Option<String>,
}

async fn parse_glossary_handler(
    Json(payload): Json<GlossaryParseInput>,
) -> std::result::Result<Json<Vec<GlossaryRule>>, ApiError> {
    let fmt = payload.format.unwrap_or_else(|| "auto".to_string());
    let rules = if fmt == "json" || payload.content.trim_start().starts_with('[') {
        parse_glossary_json(&payload.content)?
    } else {
        parse_glossary_tsv_or_csv(&payload.content)?
    };
    Ok(Json(rules))
}

#[derive(Deserialize)]
struct BatchInput {
    segments: Vec<String>,
    source_lang: Option<String>,
    target_lang: String,
    #[serde(default)]
    style: StyleHint,
    #[serde(default)]
    domain: DomainHint,
    #[serde(default)]
    route_mode: RouteMode,
    #[serde(default)]
    glossary: Vec<GlossaryRule>,
    #[serde(default)]
    protected_brands: Vec<String>,
}

async fn submit_batch_handler(
    State(state): State<AppState>,
    Json(payload): Json<BatchInput>,
) -> std::result::Result<Json<BatchJobRecord>, ApiError> {
    if payload.segments.is_empty() {
        return Err(ManyTonguesError::new(ErrorCode::EmptyInput, "Batch segments cannot be empty").into());
    }
    if payload.segments.len() > state.engine.config.runtime.limits.max_batch_segments {
        return Err(ManyTonguesError::new(
            ErrorCode::InputTooLarge,
            "Batch exceeds max_batch_segments limit",
        )
        .into());
    }
    let job_id = Uuid::new_v4().to_string();
    let rec = state.store.create_batch_job(
        &job_id,
        payload.source_lang.clone(),
        &payload.target_lang,
        &payload.segments,
    )?;
    state
        .active_controls
        .write()
        .unwrap()
        .insert(job_id.clone(), JobStatus::Running);

    spawn_batch_worker(
        state,
        job_id,
        0,
        payload.segments,
        payload.source_lang,
        payload.target_lang,
        payload.style,
        payload.domain,
        payload.route_mode,
        payload.glossary,
        payload.protected_brands,
    );

    Ok(Json(rec))
}

#[allow(clippy::too_many_arguments)]
fn spawn_batch_worker(
    state: AppState,
    job_id: String,
    start_idx: usize,
    segments: Vec<String>,
    source_lang: Option<String>,
    target_lang: String,
    style: StyleHint,
    domain: DomainHint,
    route_mode: RouteMode,
    glossary: Vec<GlossaryRule>,
    protected_brands: Vec<String>,
) {
    tokio::task::spawn_blocking(move || {
        let _ = state
            .store
            .update_batch_job(&job_id, JobStatus::Running, start_idx, None, None);

        let mut combined_text = Vec::new();
        for (idx, seg) in segments.iter().enumerate() {
            let ctl = state
                .active_controls
                .read()
                .unwrap()
                .get(&job_id)
                .copied()
                .unwrap_or(JobStatus::Running);
            if ctl == JobStatus::Paused {
                let _ = state
                    .store
                    .update_batch_job(&job_id, JobStatus::Paused, idx, None, None);
                return;
            }
            if ctl == JobStatus::Cancelled {
                let _ = state
                    .store
                    .update_batch_job(&job_id, JobStatus::Cancelled, idx, None, None);
                return;
            }
            combined_text.push(seg.clone());
        }

        let req = TranslationRequest {
            text: combined_text.join("\n"),
            source_lang,
            target_lang,
            style,
            domain,
            route_mode,
            transliteration_policy: None,
            glossary,
            protected_brands,
            carryover_context: vec![],
        };
        match state.engine.translate(&req) {
            Ok(res) => {
                let _ = state.store.save_translation(&res);
                let _ = state.store.update_batch_job(
                    &job_id,
                    JobStatus::Completed,
                    segments.len(),
                    Some(&res),
                    None,
                );
            }
            Err(err) => {
                let _ = state.store.update_batch_job(
                    &job_id,
                    JobStatus::Failed,
                    start_idx,
                    None,
                    Some(err.message),
                );
            }
        }
    });
}

async fn get_batch_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> std::result::Result<Json<BatchJobRecord>, ApiError> {
    let (rec, _) = state.store.get_batch_job(&id)?;
    Ok(Json(rec))
}

async fn pause_batch_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> std::result::Result<Json<BatchJobRecord>, ApiError> {
    state
        .active_controls
        .write()
        .unwrap()
        .insert(id.clone(), JobStatus::Paused);
    let _ = state
        .store
        .update_batch_job(&id, JobStatus::Paused, 0, None, None);
    let (rec, _) = state.store.get_batch_job(&id)?;
    Ok(Json(rec))
}

async fn resume_batch_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> std::result::Result<Json<BatchJobRecord>, ApiError> {
    let (rec, segs) = state.store.get_batch_job(&id)?;
    if rec.status == JobStatus::Completed {
        return Ok(Json(rec));
    }
    state
        .active_controls
        .write()
        .unwrap()
        .insert(id.clone(), JobStatus::Running);
    spawn_batch_worker(
        state.clone(),
        id.clone(),
        rec.completed_segments,
        segs,
        rec.source_lang.clone(),
        rec.target_lang.clone(),
        StyleHint::Neutral,
        DomainHint::General,
        RouteMode::Auto,
        vec![],
        vec![],
    );
    let (updated, _) = state.store.get_batch_job(&id)?;
    Ok(Json(updated))
}

async fn cancel_batch_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> std::result::Result<Json<BatchJobRecord>, ApiError> {
    state
        .active_controls
        .write()
        .unwrap()
        .insert(id.clone(), JobStatus::Cancelled);
    let _ = state
        .store
        .update_batch_job(&id, JobStatus::Cancelled, 0, None, None);
    let (rec, _) = state.store.get_batch_job(&id)?;
    Ok(Json(rec))
}

#[derive(Deserialize)]
struct ExportQuery {
    #[serde(default = "default_export_fmt")]
    format: ExportFormat,
}

fn default_export_fmt() -> ExportFormat {
    ExportFormat::Jsonl
}

async fn export_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Query(q): Query<ExportQuery>,
) -> std::result::Result<Response, ApiError> {
    let res = state
        .store
        .get_translation(&id)?
        .ok_or_else(|| ManyTonguesError::new(ErrorCode::BatchJobNotFound, "Export ID not found"))?;
    let (body, mime) = render_export(&res, q.format);
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, mime)],
        body,
    )
        .into_response())
}

async fn prometheus_metrics_handler(State(state): State<AppState>) -> Response {
    let snap = state.telemetry.snapshot();
    let body = render_prometheus_metrics(
        &snap,
        &state.engine.model.header.model_id,
        state.engine.vocab.vocab_size,
        state.engine.tm.entry_count(),
    );
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/plain; version=0.0.4; charset=utf-8")],
        body,
    )
        .into_response()
}

async fn validate_glossary_handler(
    Json(payload): Json<ValidateGlossaryRequest>,
) -> impl IntoResponse {
    Json(validate_glossary_rules(&payload.rules))
}

#[derive(Deserialize)]
struct SessionsQuery {
    #[serde(default = "default_sessions_limit")]
    limit: usize,
}

fn default_sessions_limit() -> usize {
    25
}

async fn sessions_handler(
    State(state): State<AppState>,
    Query(q): Query<SessionsQuery>,
) -> std::result::Result<impl IntoResponse, ApiError> {
    let rows = state.store.list_recent_translations(q.limit)?;
    Ok(Json(summarize_translation_sessions(&rows)))
}

async fn live_diagnostics_handler(State(state): State<AppState>) -> impl IntoResponse {
    Json(build_server_diagnostics(
        &state.engine.model,
        &state.engine.registry,
    ))
}

async fn matrix_csv_handler(State(state): State<AppState>) -> Response {
    let guard = state.matrix.read().unwrap();
    if let Some(m) = guard.as_ref() {
        return (
            StatusCode::OK,
            [(header::CONTENT_TYPE, "text/csv; charset=utf-8")],
            render_matrix_csv(m),
        )
            .into_response();
    }
    (StatusCode::NOT_FOUND, "No capability matrix loaded").into_response()
}

async fn readiness_handler(State(state): State<AppState>) -> Response {
    let rep = run_subsystem_readiness_checks(&state.engine, &state.store);
    let status = if rep.ready {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (status, Json(rep)).into_response()
}

async fn export_xliff_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> std::result::Result<Response, ApiError> {
    let res = state
        .store
        .get_translation(&id)?
        .ok_or_else(|| ManyTonguesError::new(ErrorCode::BatchJobNotFound, "Export ID not found"))?;
    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/xliff+xml; charset=utf-8")],
        render_xliff_12(&res),
    )
        .into_response())
}
