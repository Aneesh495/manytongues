# ADR-011: SQLite-Backed Batch Job Persistence and Pause/Resume Lifecycle

## Status
Accepted

## Context
Long document translation batches must survive process interruption, allow operators to pause, resume, or cancel queued work, and share the exact same domain pipeline as single-request synchronous and SSE streaming translation.

## Decision
`crates/manytongues-server/src/store.rs` stores batch job metadata, segment payloads, progress counters, and completed `TranslationResult` documents in SQLite (`data/manytongues.db`). Workers inspect an in-memory cancellation/pause control map between segments and checkpoint state transitions (`Queued`, `Running`, `Paused`, `Completed`, `Cancelled`, `Failed`) atomically.

## Consequences
- Operators can retrieve, resume, or export completed batch jobs by UUID after UI reloads or server restarts.
- Input bounds (`max_input_chars`, `max_batch_segments`, `max_concurrent_workers`) are validated prior to queueing.
