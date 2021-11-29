//! Axum HTTP + SSE translation server, SQLite persistent batch/revision store,
//! and provenance-preserving multi-format exporters.

pub mod doc_routes;
pub mod export;
pub mod rate_limit;
pub mod routes;
pub mod store;
pub mod telemetry;

pub use doc_routes::{translate_markdown_document, translate_subtitle_document};
pub use export::render_export;
pub use rate_limit::{ConcurrencyGuard, Permit};
pub use routes::{build_router, AppState};
pub use store::{BatchJobRecord, JobStatus, TranslationStore};
pub use telemetry::{ServerTelemetry, TelemetrySnapshot};
