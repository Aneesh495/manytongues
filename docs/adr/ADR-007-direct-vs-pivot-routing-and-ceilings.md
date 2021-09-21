# ADR-007: Explicit Direct vs Pivot Routing and Confidence Ceilings

## Status
Accepted

## Context
Any-to-any multilingual translation covers pairs with direct parallel training data (`deu_Latn->fra_Latn`), pairs connected only via a hub (`mar_Deva->eng_Latn->ukr_Cyrl`), and pairs involving unseen scripts (`ben_Beng`). Presenting all routes with identical confidence misleads operators when pivot compounding or unvalidated zero-shot decoding occurs.

## Decision
`crates/manytongues-routing/src/graph.rs` models verified directed edges in a `RoutingGraph` and assigns every route an explicit `RouteStatus` (`ValidatedDirect`, `ValidatedPivot`, `PivotDegraded`, `UnvalidatedPreview`, `Unsupported`, `AbstainedLowConfidence`) with strict confidence ceilings (`1.0`, `0.90`, `0.72`, `0.45`, `0.25`, `0.0`). `estimate_pivot_degradation` computes multi-hop compound uncertainty across script distance and morphological divergence. Unsupported pairs refuse high-confidence emission.

## Consequences
- Direct and pivot translations can be invoked side-by-side (`RouteMode::CompareDirectAndPivot`) on equal inputs.
- Unseen or disabled language pairs return explicit errors when previews are disabled, or low-confidence capped previews (`<= 0.45`) with warnings when previews are allowed.
- Automated verification rejects any evidence bundle where an unsupported cell exceeds its ceiling.
