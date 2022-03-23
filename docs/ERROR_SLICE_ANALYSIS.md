# ManyTongues Held-Out Error Slice Analysis

Total held-out segments analyzed: **400**

## Quality by Sentence Length

| Length Band | Count | Mean chrF | Numeric Fidelity | Len Ratio |
| :--- | ---: | ---: | ---: | ---: |
| long (15-24 words) | 19 | 26.17 | 94.74% | 2.59 |
| medium (7-14 words) | 53 | 20.47 | 100.00% | 1.54 |
| short (1-6 words) | 303 | 14.98 | 100.00% | 1.12 |
| very_long (25+ words) | 25 | 26.31 | 88.00% | 2.34 |

## Quality by Script Transfer Path

| Script Pair | Count | Mean chrF | Numeric Fidelity | Len Ratio |
| :--- | ---: | ---: | ---: | ---: |
| Arab->Latn | 400 | 16.95 | 99.00% | 1.32 |

## Lowest-Scoring Held-Out Samples for Triage

- `arb_Arab->fra_Latn` (chrF 0.0): src=`الأعمال الأخرى` | hyp=`Mon`
- `arb_Arab->fra_Latn` (chrF 0.0): src=`بيايو` | hyp=`Les`
- `arb_Arab->fra_Latn` (chrF 0.0): src=`برنامج المنظمة ونظامها` | hyp=`Mon dans de la un`
- `arb_Arab->fra_Latn` (chrF 0.0): src=`أعمالها:` | hyp=`Mon`
- `arb_Arab->fra_Latn` (chrF 0.0): src=`فنانون` | hyp=`Mon`
- `arb_Arab->fra_Latn` (chrF 0.0): src=`سوغيتو` | hyp=`Les`
- `arb_Arab->fra_Latn` (chrF 0.0): src=`قلعة السلط` | hyp=`Mon`
- `arb_Arab->fra_Latn` (chrF 1.8): src=`مقتل الغزي` | hyp=`Mon`
