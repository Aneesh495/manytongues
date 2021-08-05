//! Axum HTTP + SSE translation server, SQLite persistent batch/revision store,
//! and provenance-preserving multi-format exporters.

pub mod export;
pub mod routes;
pub mod store;

pub use export::render_export;
pub use routes::{build_router, AppState};
pub use store::{BatchJobRecord, JobStatus, TranslationStore};
