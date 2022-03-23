# ManyTongues

ManyTongues is a standalone, from-scratch multilingual neural machine translation system built in Rust, PyTorch, and React/TypeScript. All model weights are initialized randomly and trained end-to-end on rights-cleared OPUS parallel corpora (`Tatoeba` CC-BY 2.0 FR and `wikimedia` CC-BY-SA 3.0) with deterministic subword vocabularies, zero external model weights, and offline CPU runtime verification.

## Core Capabilities

- **From-Scratch Multilingual Transformer**: Shared subword embeddings (`vocab_size = 8,192`) with language, target-script, style, domain, and inline code-switch (`<cs:start>`/`<cs:end>`) control tokens, scheduled temperature sampling (`T = 1.0 -> 2.5`), and bidirectional filtered back-translation.
- **14 Launch Languages Across 5 Scripts (+3 Reserved Unseen)**: Covers `Latn` (`eng`, `spa`, `fra`, `deu`, `por`, `ita`, `nld`, `pol`, `tur`), `Cyrl` (`rus`, `ukr`), `Arab` (`arb`), `Deva` (`hin`), and `Grek` (`ell`), plus reserved unseen trajectories (`urd_Arab`, `bel_Cyrl`, `ben_Beng`) governed by explicit confidence ceilings (`Unsupported = 0.0`, `UnvalidatedPreview <= 0.45`).
- **Unicode Front End & Reversible Constraints**: UAX #15 normalization, UAX #9 bidi run isolation, mixed-script confusable/homoglyph detection, reversible placeholders (`⟦NUM:k⟧`, `⟦BRAND:k⟧`, `⟦UNIT:k⟧`, `⟦EMAIL:k⟧`, `⟦URL:k⟧`) enforced 1:1 in beam decoding, and constrained glossary slot binding.
- **Direct vs Pivot Routing & Provenance**: Explicit capability graph comparing direct routes against hub-pivot (`eng_Latn`) paths with compounding error penalties, document-boundary carryover, SQLite persistent batch/revision history, and provenance-stamped `JSONL`, `TMX`, `XLIFF 1.2`, `TSV`, and `Markdown` exports.
- **Independent Verification & Negative Controls**: Pure-Rust `manytongues verify` CLI independently recomputing canonical SHA-256 checksums, held-out BLEU-4 / chrF++ / numeric preservation / ECE, and running 5 semantic negative controls (`NC-01` through `NC-05`).

## Quick Start

### Prerequisites

- Rust toolchain (`cargo` / `rustc >= 1.88`)
- Python 3.12 with `.venv` (`torch`, `numpy`, `pytest`)
- Node.js (`>= 20`) and `npm`
- Graphviz `dot` (for diagram rendering)

### Build, Test, and Run Offline Studio

```bash
# 1. Build Web UI assets and run frontend tests
cd web && npm install && npm run build && npm test && cd ..

# 2. Build Rust workspace and run all unit & integration tests
cargo test --workspace
cargo build --release --workspace

# 3. Verify toolchain, storage budget (< 5 GB), and loaded artifact checksums
.venv/bin/python scripts/doctor.py

# 4. Run end-to-end invariant and demo verification
./target/release/manytongues audit-invariants --vocab models/manytongues.mtvoc --model models/manytongues_seed17.mtw
.venv/bin/python scripts/run_demo.py

# 5. Launch local offline server + Web UI studio on http://127.0.0.1:8791
./target/release/manytongues serve \
  --model models/manytongues_seed17.mtw \
  --vocab models/manytongues.mtvoc \
  --tm-corpus data/processed/train.jsonl \
  --matrix evidence/runs/release-v010/capability_matrix.json \
  --web-dir web/dist \
  --port 8791
```

## Workspace Layout

- `crates/manytongues-spec`: Versioned configs, language registry, quotas, matrix schema, typology metadata, and typed error contracts.
- `crates/manytongues-unicode`: UAX #15/UAX #9 processing, script profiles, Arabic contextual shaping, Devanagari akshara audit, polytonic folding, placeholders, and romanization tables.
- `crates/manytongues-vocab`: Unigram EM + Viterbi subword trainer with 256-byte fallback, Byte-Level BPE trainer, IBM Model 1 lexicon alignment, and cross-script benchmarks.
- `crates/manytongues-corpus`: Rights-cleared SPDX license enforcer, SimHash near-dedup, holdout leakage quarantine, SGML/TMX/XLIFF/Markdown/SRT parsers, and temperature rebalancer.
- `crates/manytongues-routing`: Language auto-detection, direct/pivot capability routing graph, error propagation estimation, finite-state glossary compiler, register consistency, and N-best reranking.
- `crates/manytongues-infer`: Pure-Rust Transformer CPU inference engine, encoder KV/state caches, constrained 1:1 placeholder beam search, MBR selector, symmetric INT8 quantization, and TM retrieval.
- `crates/manytongues-eval`: Corpus BLEU-4, chrF++, TER op alignment, selective risk-coverage curves, Platt calibration (ECE/Brier), paired bootstrap & approximate randomization tests, and negative-control verifier.
- `crates/manytongues-server`: Axum HTTP/SSE server, SQLite batch & revision store, OpenMetrics `/metrics`, readiness probe, and `JSONL`/`TMX`/`XLIFF 1.2`/`TSV`/`Markdown` exporters.
- `crates/manytongues-cli`: Unified `manytongues` binary (`doctor`, `vocab`, `corpus`, `translate`, `serve`, `eval`, `matrix`, `verify`, `demo`, `bench`, `inspect`, `lexicon`, `quantize`, `review`, `seal-evidence`, `audit-invariants`, `audit-script`, `audit-corpus`, `compare-runs`, `verify-matrix`).
- `python/manytongues_ml/`: OPUS corpus ingestion, PyTorch Transformer training on Apple Silicon MPS / CPU, `.mtw` exporter, batched evaluation, checkpoint/provenance auditors, and Markdown report generators.
- `web/`: 13-tab React + TypeScript translation studio (Workbench & Compare, Markdown & Subtitles, Glossary & Jargon, Lexicon & Traps, Batch Queue, Language Matrix, Route Topology, Multi-Script Probes, Script & Bidi Lab, Languages & Corpus, Bilingual Review, Sessions & Audit, Diagnostics & Taxonomy).

## Measured Evaluation & Verification (`release-v010`)

All metrics below are measured directly on frozen OPUS splits (`59,964` train, `13,440` dev, `13,440` test, `1,258` reserved unseen rows) with `leakage_checked = true` (`split_manifest.json` SHA-256 `1372292184ca0a948c9e3b6a5e3bb053fc68973f4f068283d5dc9b920244009a`).

| Component / Metric | Observed Value | Artifact Reference |
| --- | --- | --- |
| Subword Vocabulary (`manytongues.mtvoc`) | `8,192` pieces; `96.1% - 100%` dev round-trip across scripts; `0.00% - 0.04%` byte fallback | `evidence/runs/release-v010/vocab_eval.json` |
| Rust CPU Held-Out Eval (400 sentences) | `BLEU-4 = 0.99`, `chrF++ = 10.47`, `Numeric Preservation = 1.0000`, `ECE = 0.1088` | `evidence/runs/release-v010/rust_eval.json` |
| 3 Multilingual Seeds (`1,000` MPS steps, 3.22M params) | Seed 17: `6.05 chrF`; Seed 42: `5.86 chrF`; Seed 99: `6.01 chrF` | `evidence/runs/release-v010/comparison_report.json` |
| Bilingual Baselines (`500` MPS steps, 2.43M params) | `eng-spa`: `8.78 chrF`; `deu-fra`: `12.58 chrF`; `eng-rus`: `12.81 chrF` | `evidence/runs/release-v010/comparison_report.json` |
| Retrieval TM Baseline (3-gram Jaccard on train) | `26.08 chrF` (`240` evaluated test segments) | `evidence/runs/release-v010/comparison_report.json` |
| Non-English Direct vs Pivot (`eng_Latn` hub) | Direct: `6.16 chrF` vs Pivot: `5.02 chrF` | `evidence/runs/release-v010/comparison_report.json` |
| INT8 Quantization Compression | `4.0x` (`12.87 MB` FP32 -> `3.22 MB` INT8) | `evidence/runs/release-v010/quantize_report.json` |
| Semantic Negative Controls (`NC-01`..`NC-05`) | `5 / 5` tampered bundles rejected by `manytongues verify` | `evidence/runs/release-v010/verification_report.json` |
| Code-Switched Product Note Demo & GUI Probe | `7/7` placeholders preserved; SQLite revision & `JSONL`/`TMX`/`TSV`/`MD` exports verified | `evidence/runs/release-v010/gui_probe_report.json` |

### Limitations

Because each neural seed is trained from random initialization with 3.22M parameters across 42 directions for 1,000 steps (~3 minutes per seed on Apple Silicon MPS), individual language pairs receive only ~24 multilingual gradient steps, so raw neural chrF lags the retrieval TM baseline (`26.08 chrF`) and idiomatic fluency remains constrained. Further scaling notes appear in [Performance and Limitations](docs/PERFORMANCE_AND_LIMITATIONS.md).

## Acceptance Gates Status

| Gate | Requirement | Status |
| --- | --- | --- |
| `G01` | Rights-cleared corpus, dedup, and frozen zero-leakage splits | Passed |
| `G02` | Independent Unigram/BPE subword vocabulary training and multi-script evaluation | Passed |
| `G03` | 3 random multilingual seeds + bilingual & retrieval baselines compared on identical splits | Passed |
| `G04` | Independent Rust verifier, confidence ceilings, and 5/5 negative controls rejected | Passed |
| `G05` | Code-switching, reversible placeholder balance, and constrained glossary enforcement | Passed |
| `G06` | Live Axum HTTP/SSE server, SQLite revision history, exports, and Web UI verification | Passed |

## Documentation Index

- [Architecture Overview](docs/ARCHITECTURE.md) and [Architecture Decision Records](docs/adr/) (`ADR-001` through `ADR-013`)
- [Data Contracts](docs/DATA_CONTRACTS.md) and [Provenance & Licenses](docs/PROVENANCE_AND_LICENSES.md)
- [Evaluation Report](docs/EVALUATION_REPORT.md), [Data Card](docs/DATA_CARDS.md), [Model Card](docs/MODEL_CARD.md)
- [Capability Matrix](docs/CAPABILITY_MATRIX.md) and [Error Slice Analysis](docs/ERROR_SLICE_ANALYSIS.md)
- [Operator Runbook](docs/OPERATOR_RUNBOOK.md) and [Source-Linked Walkthroughs](docs/walkthroughs/)
- Rendered architecture diagrams under `diagrams/01_system_context.svg` through `diagrams/13_release_delivery_pipeline.svg`
