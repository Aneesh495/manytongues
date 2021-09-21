# ADR-008: Constrained Glossary Slot Binding and Protected Brand Conservation

## Status
Accepted

## Context
Technical product notes and domain documents require exact adherence to approved terminology and protected brand names across both direct and pivot routes, even when the underlying neural model was trained on general-domain parallel corpora.

## Decision
`crates/manytongues-routing/src/glossary.rs` parses CSV, TSV, and JSON jargon rules, performs longest-match boundary-aware substitution into explicit reversible term slots (`⟦TERM:k⟧`), enforces 1:1 placeholder conservation inside `decode_beam` (masking unrequested slots and already-emitted slots), and runs `apply_glossary_constraints` post-decode to rehydrate terms and record `GlossaryViolation` telemetry.

## Consequences
- Protected brands and glossary rules remain invariant across single-hop direct and multi-hop pivot translations.
- Every segment records whether adherence came from slot rehydration, post-decode lexical override, or constraint injection.
- Operators can edit jargon files live in the Web UI or pass them via `--glossary` in the CLI.
