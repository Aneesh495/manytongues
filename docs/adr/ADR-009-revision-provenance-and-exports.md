# ADR-009: Cryptographic Revision Provenance and Exact Export Formats

## Status
Accepted

## Context
Post-editing machine translations in collaborative localization workflows requires preserving the original source digest, model/vocabulary hashes, segment alignment, and an auditable trail of human edits across exported deliverables.

## Decision
Every `TranslationResult` embeds a `ProvenanceRecord` carrying `source_sha256`, `model_sha256`, `vocab_sha256`, `registry_revision`, and an ordered list of `RevisionEntry` items. Applying a segment edit via `/api/v1/revise` computes `RevisionEntry::compute_hash` over `(revision, segment_index, previous_text, updated_text, timestamp)` and persists the updated state in SQLite. Exporters (`JSONL`, `TMX 1.4b`, `TSV`, `Markdown`) preserve both aligned segments and provenance records.

## Consequences
- Human post-edits cannot silently overwrite model outputs without leaving a verifiable SHA-256 revision entry.
- The evidence verifier (`manytongues-eval/src/verifier.rs`) recomputes revision hashes and rejects tampered provenance chains even when outer bundle hashes are updated.
