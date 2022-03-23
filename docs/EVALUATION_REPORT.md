# ManyTongues Evaluation Report

- Verified: `True`
- Bundle SHA-256 Valid: `True`
- Recomputed BLEU-4: `0.99`
- Recomputed chrF++: `10.47`
- Recomputed Numeric Preservation: `1.0000`
- Expected Calibration Error (ECE): `0.1088`

## Multilingual Seeds vs Baselines (chrF)

| System | Mean chrF | Mean Latency (ms) |
| --- | --- | --- |
| manytongues-multi-seed17 (seed 17) | 6.05 | 38.79 |
| manytongues-multi-seed42 (seed 42) | 5.86 | 36.52 |
| manytongues-multi-seed99 (seed 99) | 6.01 | 36.22 |
| Baseline: bilingual_eng_spa | 8.78 | 31.64 |
| Baseline: bilingual_deu_fra | 12.58 | 28.16 |
| Baseline: bilingual_eng_rus | 12.81 | 26.95 |
| Retrieval TM Baseline | 26.08 | - |

## Direct vs Pivot Routing Comparison (Non-English Pairs)

- Direct Non-English Mean chrF: `6.16`
- Pivot via `eng_Latn` Mean chrF: `5.02`

## Capability Matrix Summary

- `PivotDegraded`: 136 directed pairs
- `Unsupported`: 32 directed pairs
- `UnvalidatedPreview`: 58 directed pairs
- `ValidatedDirect`: 42 directed pairs
- `ValidatedPivot`: 4 directed pairs

## Semantic Negative Controls

| Control ID | Description | Rejected by Verifier |
| --- | --- | --- |
| `NC-01_NUMBERS_CHANGED` | Altered numeric quantities in hypothesis with recomputed SHA-256 | `True` |
| `NC-02_UNSUPPORTED_HIGH_CONFIDENCE` | Unsupported pair assigned 0.96 confidence with recomputed SHA-256 | `True` |
| `NC-03_SUMMARY_SCORE_INFLATION` | Inflated claimed chrF++ by +18.0 with recomputed SHA-256 | `True` |
| `NC-04_PROVENANCE_TAMPER` | Mutated revision history text with recomputed bundle SHA-256 | `True` |
| `NC-05_LEAKAGE_UNCHECKED` | Cleared split leakage verification gate with recomputed SHA-256 | `True` |
