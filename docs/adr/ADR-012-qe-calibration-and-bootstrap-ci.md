# ADR-012: Calibrated Quality Estimation and Paired Bootstrap Significance

## Status
Accepted

## Context
Raw decoder log-probabilities are uncalibrated across language pairs of differing fertility and script structure, while point differences in BLEU or chrF++ across small held-out sets can be statistically noisy.

## Decision
`crates/manytongues-eval/src/qe.rs` and `python/manytongues_ml/calibrator.py` fit Platt logistic calibration parameters from decoder margins, attention coverage, and entropy against held-out development quality, reporting Expected Calibration Error (ECE) and Brier score. `crates/manytongues-eval/src/bootstrap.rs` runs deterministic 1,000-resample paired bootstrap tests (`paired_bootstrap_chrf`) to quantify 95% confidence intervals between direct, pivot, and baseline systems.

## Consequences
- Confidence values map meaningfully to expected chrF++ reliability and respect route-status ceilings.
- Comparative claims between direct routing, pivot routing, bilingual baselines, and retrieval TM report uncertainty bounds alongside point scores.
