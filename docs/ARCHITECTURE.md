# ManyTongues Architecture

ManyTongues is a standalone, from-scratch multilingual neural machine translation system built around a shared Rust domain core, a PyTorch random-initialization training pipeline, and a React/TypeScript workbench UI served directly by the compiled Rust server.

## Architectural Layers

1. **Specification and Registry (`crates/manytongues-spec`)**
   - Versioned configuration validation (`manytongues.config.v1`), typed error taxonomy (`ManyTonguesError`), request/response contracts, and an extensible `LanguageRegistry` (`manytongues.registry.v1`) modeling 14 launch languages across 5 scripts (`Latn`, `Cyrl`, `Arab`, `Deva`, `Grek`) plus 3 reserved unseen trajectories (`urd_Arab`, `bel_Cyrl`, `ben_Beng`).
2. **Unicode and Script Front End (`crates/manytongues-unicode`)**
   - UAX #15 normalization (`NFC`, `NFD`, `NFKC`, `NFKD`), UAX #9 directional run analysis with Unicode isolate wrapping, code-switch span segmentation, cross-script confusable/homoglyph detection, reversible numeric/currency/brand/URL placeholder extraction, locale numeral formatting, morphological compound splitting, and rule-based transliteration.
3. **Subword Vocabulary and Lexicon Engine (`crates/manytongues-vocab`)**
   - SentencePiece-compatible Unigram EM trainer and Viterbi tokenizer with 256 byte-fallback tokens (`<0x00>`..`<0xFF>`), explicit control tokens (`<lang:...>`, `<script:...>`, `<style:...>`, `<domain:...>`, `<cs:start>`, `<cs:end>`), stochastic subword lattice sampling, comparative BPE baseline, and IBM Model 1 symmetrized word alignment.
4. **Corpus Ingestion and Leakage Prevention (`crates/manytongues-corpus`)**
   - Rights-cleared `LicenseLedger`, exact SHA-256 and 64-bit SimHash near-duplicate filtering, dynamic programming sentence alignment, TMX 1.4b / XLIFF 2.0 XML importers, corpus balance Gini diagnostics, and cross-pair held-out hash purging prior to split freezing.
5. **Routing, Glossaries, and Carryover (`crates/manytongues-routing`)**
   - Script and character n-gram language auto-detector, directed `RoutingGraph` resolving direct vs hub-pivot paths with `RouteStatus` confidence ceilings, pivot error propagation estimator, CSV/TSV/JSON jargon parser with slot binding, and document carryover + T-V register consistency auditing.
6. **Pure-Rust Inference and Quantization (`crates/manytongues-infer`)**
   - Pre-RMSNorm encoder-decoder Transformer CPU inference engine with KV-caching, tied embeddings, constrained 1:1 placeholder beam search, symmetric INT8 weight quantization, fuzzy Translation Memory (TM) baseline, and multi-signal candidate rescoring.
7. **Evaluation, Calibration, and Verification (`crates/manytongues-eval`)**
   - From-scratch corpus/sentence BLEU-4, chrF++, TER, numeric preservation, Platt confidence calibration (ECE, Brier), paired bootstrap resampling (1,000 resamples), 9-class bilingual error taxonomy, and independent evidence verification with five semantic negative controls.
8. **HTTP/SSE Server, CLI, and Web UI (`crates/manytongues-server`, `crates/manytongues-cli`, `web/`)**
   - Axum REST and SSE server, SQLite persistence for translation revisions and pausable/resumable batch jobs, provenance-preserving exporters (`JSONL`, `TMX`, `TSV`, `Markdown`, `XLIFF 1.2`), unified `manytongues` CLI, and an original 13-tab React workbench.

## Architecture Diagrams

All editable `.dot` sources and rendered `.svg` diagrams reside under `diagrams/`:

- `diagrams/01_system_context.svg`
- `diagrams/02_component_architecture.svg`
- `diagrams/03_unicode_frontend_pipeline.svg`
- `diagrams/04_subword_and_lexicon_eval.svg`
- `diagrams/05_corpus_dedup_split_freeze.svg`
- `diagrams/06_multilingual_transformer.svg`
- `diagrams/07_scheduled_sampling_and_bt.svg`
- `diagrams/08_direct_vs_pivot_routing.svg`
- `diagrams/09_glossary_and_carryover.svg`
- `diagrams/10_qe_calibration_and_taxonomy.svg`
- `diagrams/11_batch_persistence_recovery.svg`
- `diagrams/12_evidence_verifier_negative_controls.svg`
- `diagrams/13_release_delivery_pipeline.svg`
