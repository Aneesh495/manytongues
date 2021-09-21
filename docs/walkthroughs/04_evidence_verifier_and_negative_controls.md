# Walkthrough 04: Independent Evidence Verification and Semantic Negative Controls

This walkthrough explains how ManyTongues guards against silent evaluation regressions, falsified summaries, and unsafe confidence emission.

## Pipeline Trace

1. **Acceptance Campaign Orchestration** ([verifier.py](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/python/manytongues_ml/verifier.py))
   - Runs vocabulary evaluation, 3-seed multilingual + bilingual baseline + retrieval TM comparison, Rust `eval` on frozen `test.jsonl`, full capability `matrix` generation, and the code-switched product note `demo`.
   - Seals all recorded examples, hashes (`source_revision`, `vocab_sha256`, `model_sha256`, `split_manifest_sha256`), and summary metrics into `evidence_bundle.json`.
2. **Independent Recomputation** ([verifier.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-eval/src/verifier.rs))
   - `verify_evidence_bundle` parses `evidence_bundle.json` and recomputes corpus BLEU-4, chrF++, numeric preservation, Expected Calibration Error, confidence ceilings, and revision provenance hashes directly from raw per-example rows.
3. **Five Semantic Negative Controls**
   - `run_negative_controls` constructs five mutated bundles (`NC-01_NUMBERS_CHANGED`, `NC-02_UNSUPPORTED_HIGH_CONFIDENCE`, `NC-03_SUMMARY_SCORE_INFLATION`, `NC-04_PROVENANCE_TAMPER`, `NC-05_LEAKAGE_UNCHECKED`), recomputes valid outer `bundle_sha256` digests on each, and verifies that `verify_evidence_bundle` rejects all five.

## Verification

```bash
cargo run --release --bin manytongues -- verify --evidence evidence/runs/latest/evidence_bundle.json --run-negative-controls
```
