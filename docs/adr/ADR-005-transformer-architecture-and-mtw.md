# ADR-005: Pre-RMSNorm Encoder-Decoder Transformer with Tied Embeddings

## Status
Accepted

## Context
ManyTongues requires a genuine from-scratch multilingual sequence-to-sequence architecture that trains reliably on single-host Apple Silicon (MPS) from random initialization and exports compact weights for pure-Rust offline CPU decoding.

## Decision
`python/manytongues_ml/model.py` and `crates/manytongues-infer/src/weights.rs` implement an identical pre-RMSNorm Transformer encoder-decoder with shared source-target subword embeddings tied to the output projection, sinusoidal positional encodings, multi-head self/cross attention without attention biases, and tanh-GELU feed-forward blocks. Weights serialize to the custom checksummed `.mtw` (`MTW1`) binary format.

## Consequences
- Offline translation runs directly inside the compiled Rust binary (`manytongues`) with zero Python runtime dependency.
- Tied embeddings reduce parameter count and memory footprint while sharing subword representations across related scripts and cognates.
- Payload SHA-256 verification inside `load_mtw_file` prevents silent execution against corrupted or mismatched checkpoints.
