//! Pure-Rust multilingual Transformer encoder-decoder inference engine, constrained
//! beam search, retrieval TM baseline, `.mtw` binary weight loader, and end-to-end
//! translation orchestrator.

pub mod attention_align;
pub mod batch_exec;
pub mod beam;
pub mod beam_constraints;
pub mod cache_lru;
pub mod engine;
pub mod hybrid_decoder;
pub mod kv_arena;
pub mod quantize;
pub mod rescore;
pub mod retrieval;
pub mod streaming_utf8;
pub mod tensor;
pub mod weights;

pub use attention_align::{analyze_attention_matrix, AlignmentMatrixReport, AttentionLink};
pub use batch_exec::{execute_bounded_batch, BatchProgress};
pub use beam::{decode_beam, BeamOutput, DecodeStats, StreamDelta};
pub use beam_constraints::{FsaBeamState, GlossaryConstraintFsa};
pub use cache_lru::SegmentTranslationCache;
pub use engine::{TranslationEngine, TranslationEngineConfig};
pub use hybrid_decoder::{select_hybrid_hypothesis, HybridDecodePolicy, HybridSelection};
pub use kv_arena::{ArenaConfig, ArenaStats, KvArenaTracker};
pub use quantize::{dequantize_int8, estimate_model_memory, quantize_symmetric_int8, MemoryFootprintReport, QuantizedTensor};
pub use rescore::{rescore_candidates, RescoreWeights, ScoredCandidate};
pub use retrieval::{RetrievalMatch, TranslationMemory};
pub use streaming_utf8::StreamingDecoderState;
pub use weights::{load_mtw_file, save_mtw_file, ManyTonguesModel, MtwHeader, TensorMeta, MTW_MAGIC};
