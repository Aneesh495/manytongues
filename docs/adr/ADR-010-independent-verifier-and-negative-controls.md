# ADR-010: Independent Evidence Verification and Semantic Negative Controls

## Status
Accepted

## Context
Checksums alone only verify that bytes did not change after sealing; they do not detect inflated summary metrics, silent numeric corruption, confidence ceiling violations, or leaked evaluation sets embedded prior to hashing.

## Decision
`crates/manytongues-eval/src/verifier.rs` implements `verify_evidence_bundle`, which independently recomputes corpus BLEU-4, chrF++, numeric preservation, Expected Calibration Error, confidence ceilings, split leakage flags, and revision hashes from raw recorded examples. `run_negative_controls` synthesizes five adversarial bundles, mutating semantic invariants AND recomputing valid SHA-256 bundle hashes, requiring the verifier to reject every control.

## Consequences
- Ordinary hash recomputation cannot mask altered numbers, inflated scores, unsupported high confidence, or broken revision trails.
- Every release acceptance run executes all five negative controls as a mandatory pass gate.
