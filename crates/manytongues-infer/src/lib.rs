//! Pure-Rust multilingual Transformer encoder-decoder inference engine, constrained
//! beam search, retrieval TM baseline, `.mtw` binary weight loader, and end-to-end
//! translation orchestrator.

pub mod attention_align;
pub mod batch_exec;
pub mod beam;
pub mod beam_constraints;
pub mod beam_constraints_v2;
pub mod beam_diagnostics;
pub mod beam_rescorer_v2;
pub mod cache_lru;
pub mod cross_attn_align;
pub mod decode_scheduler;
pub mod decoding_policy;
pub mod encoder_cache;
pub mod engine;
pub mod hybrid_decoder;
pub mod kv_arena;
pub mod kv_quant;
pub mod quantize;
pub mod rescore;
pub mod retrieval;
pub mod streaming_utf8;
pub mod tensor;
pub mod weight_inspector;
pub mod weights;

pub use attention_align::{analyze_attention_matrix, AlignmentMatrixReport, AttentionLink};
pub use batch_exec::{execute_bounded_batch, BatchProgress};
pub use beam::{decode_beam, BeamOutput, DecodeStats, StreamDelta};
pub use beam_constraints::{FsaBeamState, GlossaryConstraintFsa};
pub use beam_constraints_v2::{MultiSlotConstraintTracker, PhraseConstraint};
pub use beam_diagnostics::{analyze_beam_decode, ngram_repetition_ratio, BeamStepRecord, BeamTraceReport};
pub use beam_rescorer_v2::{mbr_select_best, MbrCandidateScore};
pub use cache_lru::SegmentTranslationCache;
pub use cross_attn_align::{
    extract_bipartite_alignment, BipartiteAlignmentResult, WordAlignmentEdge,
};
pub use decode_scheduler::{schedule_token_batches, QueuedSegment, SchedulePlan, ScheduledBatch};
pub use decoding_policy::{compute_decode_horizon, DecodeHorizonPlan};
pub use encoder_cache::EncoderStateCache;
pub use engine::{TranslationEngine, TranslationEngineConfig};
pub use hybrid_decoder::{select_hybrid_hypothesis, HybridDecodePolicy, HybridSelection};
pub use kv_arena::{ArenaConfig, ArenaStats, KvArenaTracker};
pub use kv_quant::{kv_cosine_fidelity, QuantizedKvTensor};
pub use quantize::{dequantize_int8, estimate_model_memory, quantize_symmetric_int8, MemoryFootprintReport, QuantizedTensor};
pub use rescore::{rescore_candidates, RescoreWeights, ScoredCandidate};
pub use retrieval::{RetrievalMatch, TranslationMemory};
pub use streaming_utf8::StreamingDecoderState;
pub use weight_inspector::{inspect_model_weights, TensorHealthStats, WeightHealthReport};
pub use weights::{load_mtw_file, save_mtw_file, ManyTonguesModel, MtwHeader, TensorMeta, MTW_MAGIC};
