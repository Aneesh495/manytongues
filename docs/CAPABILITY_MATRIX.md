# ManyTongues Language-Direction Capability Matrix

- Total directed cells tracked: **272**
- Status counts: `{"unvalidated_preview": 58, "unsupported": 32, "pivot_degraded": 136, "validated_direct": 42, "validated_pivot": 4}`

## Multi-Seed & Baseline Comparison

| System | Overall BLEU-4 | Overall chrF++ |
| :--- | ---: | ---: |
| Multilingual Seed 17 | 0.00 | 0.00 |
| Multilingual Seed 42 | 0.00 | 0.00 |
| Multilingual Seed 99 | 0.00 | 0.00 |
| Bilingual `None` | 0.00 | 0.00 |
| Bilingual `None` | 0.00 | 0.00 |
| Bilingual `None` | 0.00 | 0.00 |

## Held-Out Pair Breakdown (Top 25 Evaluated)

| Direction | Status | Hop Path | Sentences | chrF++ | Numeric | Ceiling |
| :--- | :--- | :--- | ---: | ---: | ---: | ---: |
| `arb_Arab -> fra_Latn` | `validated_direct` | `arb_Arab -> fra_Latn` | 80 | 12.62 | 100.00% | - |
| `arb_Arab -> eng_Latn` | `validated_direct` | `arb_Arab -> eng_Latn` | 320 | 9.93 | 100.00% | - |
| `fra_Latn -> deu_Latn` | `validated_direct` | `fra_Latn -> deu_Latn` | 24 | 9.79 | N/A | - |
| `eng_Latn -> deu_Latn` | `validated_direct` | `eng_Latn -> deu_Latn` | 24 | 9.66 | N/A | - |
| `spa_Latn -> deu_Latn` | `validated_direct` | `spa_Latn -> deu_Latn` | 24 | 9.35 | N/A | - |
| `eng_Latn -> por_Latn` | `validated_direct` | `eng_Latn -> por_Latn` | 24 | 9.18 | N/A | - |
| `deu_Latn -> spa_Latn` | `validated_direct` | `deu_Latn -> spa_Latn` | 24 | 8.31 | N/A | - |
| `fra_Latn -> spa_Latn` | `validated_direct` | `fra_Latn -> spa_Latn` | 24 | 8.16 | N/A | - |
| `por_Latn -> eng_Latn` | `validated_direct` | `por_Latn -> eng_Latn` | 24 | 7.98 | N/A | - |
| `por_Latn -> spa_Latn` | `validated_direct` | `por_Latn -> spa_Latn` | 24 | 7.78 | N/A | - |
| `fra_Latn -> rus_Cyrl` | `validated_direct` | `fra_Latn -> rus_Cyrl` | 24 | 7.69 | N/A | - |
| `rus_Cyrl -> deu_Latn` | `validated_direct` | `rus_Cyrl -> deu_Latn` | 24 | 7.38 | N/A | - |
| `spa_Latn -> por_Latn` | `validated_direct` | `spa_Latn -> por_Latn` | 24 | 7.16 | N/A | - |
| `spa_Latn -> eng_Latn` | `validated_direct` | `spa_Latn -> eng_Latn` | 24 | 7.12 | N/A | - |
| `deu_Latn -> eng_Latn` | `validated_direct` | `deu_Latn -> eng_Latn` | 24 | 6.98 | N/A | - |
| `mar_Deva -> eng_Latn` | `validated_direct` | `mar_Deva -> eng_Latn` | 24 | 6.80 | N/A | - |
| `bul_Cyrl -> eng_Latn` | `validated_direct` | `bul_Cyrl -> eng_Latn` | 24 | 6.79 | N/A | - |
| `rus_Cyrl -> eng_Latn` | `validated_direct` | `rus_Cyrl -> eng_Latn` | 24 | 6.71 | N/A | - |
| `swh_Latn -> eng_Latn` | `validated_direct` | `swh_Latn -> eng_Latn` | 24 | 6.71 | N/A | - |
| `eng_Latn -> bul_Cyrl` | `validated_direct` | `eng_Latn -> bul_Cyrl` | 24 | 6.57 | N/A | - |
| `eng_Latn -> swh_Latn` | `validated_direct` | `eng_Latn -> swh_Latn` | 24 | 6.38 | N/A | - |
| `ell_Grek -> eng_Latn` | `validated_direct` | `ell_Grek -> eng_Latn` | 24 | 5.96 | N/A | - |
| `eng_Latn -> spa_Latn` | `validated_direct` | `eng_Latn -> spa_Latn` | 24 | 5.93 | N/A | - |
| `eng_Latn -> mar_Deva` | `validated_direct` | `eng_Latn -> mar_Deva` | 24 | 5.92 | N/A | - |
| `fra_Latn -> eng_Latn` | `validated_direct` | `fra_Latn -> eng_Latn` | 24 | 5.92 | N/A | - |
