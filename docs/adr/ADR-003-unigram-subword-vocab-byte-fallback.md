# ADR-003: Shared Unigram Subword Vocabulary with Byte Fallback

## Status
Accepted

## Context
A multilingual encoder-decoder trained from random weights must represent 14+ languages across five scripts without exploding the softmax matrix or collapsing unseen characters (such as Bengali `ben_Beng` during unseen-script evaluation) into `<unk>`.

## Decision
ManyTongues trains a shared Unigram Language Model vocabulary (`crates/manytongues-vocab/src/unigram.rs`) using iterative Expectation-Maximization and loss-based pruning, prepending explicit non-splittable control symbols (`<pad>`, `<bos>`, `<eos>`, `<unk>`, `<cs:start>`, `<cs:end>`, `<lang:...>`, `<script:...>`, `<style:...>`, `<domain:...>`, placeholder slots, and 256 UTF-8 byte-fallback tokens `<0x00>` through `<0xFF>`).

## Consequences
- Any valid UTF-8 input across unseen writing systems encodes and decodes with zero `<unk>` tokens.
- Both the Rust runtime (`manytongues-vocab`) and Python PyTorch trainer (`manytongues_ml/vocab.py`) share an identical Viterbi segmentation algorithm and canonical SHA-256 checksum envelope (`.mtvoc`).
- Independent tokenization and lexicon metrics (`evaluate_tokenization`, `IbmModel1`, `BpeModel`) can benchmark vocabulary fertility and fragmentation separately from neural weights.
