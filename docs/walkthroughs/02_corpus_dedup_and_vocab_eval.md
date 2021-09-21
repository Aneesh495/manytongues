# Walkthrough 02: Leakage-Free OPUS Ingestion, Subword Training, and Lexicon Independence

This walkthrough documents how ManyTongues ingests rights-cleared parallel datasets, prevents cross-pair data leakage, and benchmarks tokenization independently of neural model weights.

## Pipeline Trace

1. **Rights-Cleared License Gate** ([license.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-corpus/src/license.rs), [corpus.py](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/python/manytongues_ml/corpus.py))
   - `LicenseLedger::verify_corpus` validates each corpus ID against explicit attribution licenses (`CC-BY 2.0 FR` for OPUS Tatoeba, `CC-BY-SA 3.0` for OPUS Wikimedia) before ingestion.
2. **Per-Pair Deduplication and Held-Out Purge** ([dedup.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-corpus/src/dedup.rs), [partition.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-corpus/src/partition.rs))
   - `Deduplicator` removes exact normalized SHA-256 duplicates and 64-bit SimHash near-duplicates (`max_hamming = 2`) per directed pair.
   - `build_frozen_splits` isolates reserved unseen languages (`urd_Arab`, `bel_Cyrl`, `ben_Beng`) into `unseen_test.jsonl`, carves `dev.jsonl` and `test.jsonl`, and purges any sentence present in held-out splits from `train.jsonl`.
   - `verify_no_split_leakage` confirms zero cross-split sentence overlap before writing `split_manifest.json`.
3. **Independent Unigram, BPE, and IBM-1 Lexicon Evaluation** ([unigram.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-vocab/src/unigram.rs), [ibm1.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-vocab/src/ibm1.rs), [eval.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-vocab/src/eval.rs))
   - `manytongues vocab train` fits the Unigram EM subword table with 256 byte-fallback tokens.
   - `manytongues vocab eval` computes fertility, byte-fallback rate, round-trip accuracy, comparative BPE fertility, and glossary term fragmentation independently of any `.mtw` weights.

## Verification

```bash
cargo run --release --bin manytongues -- corpus check-leakage --train data/processed/train.jsonl --eval data/processed/test.jsonl
```
