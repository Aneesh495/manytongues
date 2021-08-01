//! Pure-Rust multilingual Transformer encoder-decoder inference engine, constrained
//! beam search, retrieval TM baseline, `.mtw` binary weight loader, and end-to-end
//! translation orchestrator.

pub mod beam;
pub mod engine;
pub mod retrieval;
pub mod tensor;
pub mod weights;

pub use beam::{decode_beam, BeamOutput, DecodeStats, StreamDelta};
pub use engine::{TranslationEngine, TranslationEngineConfig};
pub use retrieval::{RetrievalMatch, TranslationMemory};
pub use weights::{load_mtw_file, save_mtw_file, ManyTonguesModel, MtwHeader, TensorMeta, MTW_MAGIC};
