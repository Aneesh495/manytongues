//! Axum HTTP + SSE translation server, SQLite persistent batch/revision store,
//! and provenance-preserving multi-format exporters.

pub mod audit_routes;
pub mod diff_routes;
pub mod doc_routes;
pub mod export;
pub mod export_xliff;
pub mod glossary_api;
pub mod health_probe;
pub mod metrics_prom;
pub mod rate_limit;
pub mod rate_policy;
pub mod routes;
pub mod session_api;
pub mod store;
pub mod telemetry;

pub use audit_routes::{build_server_diagnostics, ScriptMetadataEntry, ServerDiagnosticsPayload};
pub use diff_routes::render_matrix_csv;
pub use doc_routes::{translate_markdown_document, translate_subtitle_document};
pub use export::render_export;
pub use export_xliff::render_xliff_12;
pub use glossary_api::{validate_glossary_rules, GlossaryConflict, ValidateGlossaryRequest, ValidateGlossaryResponse};
pub use health_probe::{run_subsystem_readiness_checks, ReadinessProbeReport, SubsystemCheck};
pub use metrics_prom::{render_prometheus_metrics, RuntimeMetricsSummary};
pub use rate_limit::{ConcurrencyGuard, Permit};
pub use rate_policy::{RateCheckVerdict, RatePolicyTracker, RateQuotaConfig};
pub use routes::{build_router, AppState};
pub use session_api::{summarize_translation_sessions, SessionHistoryResponse, SessionSummaryItem};
pub use store::{BatchJobRecord, JobStatus, TranslationStore};
pub use telemetry::{ServerTelemetry, TelemetrySnapshot};
