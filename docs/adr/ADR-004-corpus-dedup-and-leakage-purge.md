# ADR-004: Cross-Pair Sentence Disjointness and SimHash Leakage Prevention

## Status
Accepted

## Context
Community parallel corpora such as OPUS Tatoeba repeat high-frequency English source sentences across multiple target languages. Naive per-pair random splitting allows the same English sentence to appear in `eng_Latn->spa_Latn` training data and `arb_Arab->eng_Latn` evaluation data.

## Decision
`crates/manytongues-corpus/src/partition.rs` first applies per-pair exact SHA-256 and 64-bit SimHash near-duplicate filtering (`max_hamming = 2`), reserves unseen languages and held-out cross-pairs, carves `dev` and `test`, and then purges from `train` any sentence whose normalized source or target hash appears anywhere in `dev`, `test`, or `unseen_test`. `verify_no_split_leakage` enforces zero overlap before emitting `split_manifest.json`.

## Consequences
- Frozen evaluation sets share zero source or target sentences with any training split across all 42 directed pairs.
- Some English-centric pairs experience bounded count reductions when common Tatoeba prompts are filtered, which is transparently recorded in `split_manifest.json`.
- Splits are frozen and hashed prior to vocabulary fitting and neural model initialization.
