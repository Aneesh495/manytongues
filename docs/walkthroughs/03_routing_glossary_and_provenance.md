# Walkthrough 03: Direct vs Pivot Routing, Glossary Enforcement, and Revision Provenance

This walkthrough covers the end-to-end runtime path shared by the CLI (`manytongues translate` / `demo`) and HTTP server (`/api/v1/translate`, `/api/v1/revise`, `/api/v1/export/{id}`).

## Pipeline Trace

1. **Language Auto-Detection and Route Planning** ([detect.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-routing/src/detect.rs), [graph.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-routing/src/graph.rs))
   - When `source_lang` is omitted, `detect_language` scores script histograms, orthographic markers, anchor words, and character n-grams, reducing confidence on short or code-switched inputs.
   - `RoutingGraph::plan_route` evaluates direct edges vs hub-pivot paths via `eng_Latn`, capping confidence according to `RouteStatus::confidence_ceiling()` and computing pivot degradation estimates in [error_prop.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-routing/src/error_prop.rs).
2. **Glossary Slot Binding and Engine Execution** ([glossary.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-routing/src/glossary.rs), [engine.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-infer/src/engine.rs))
   - `prepare_glossary_substitutions` binds longest-match jargon phrases to `⟦TERM:k⟧` slots prior to placeholder extraction.
   - `TranslationEngine::execute_route` runs encoder-decoder beam search across each hop in `route.hops` and calls `apply_glossary_constraints` post-decode.
3. **Human Post-Editing and Provenance Export** ([store.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-server/src/store.rs), [export.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-server/src/export.rs))
   - `TranslationStore::apply_revision` records a SHA-256 `RevisionEntry` in SQLite for every human edit, and `render_export` exports `JSONL`, `TMX 1.4b`, `TSV`, or `Markdown` with intact source and revision hashes.

## Verification

```bash
.venv/bin/python scripts/run_demo.py
```
