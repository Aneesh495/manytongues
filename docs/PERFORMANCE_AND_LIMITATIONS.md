# Performance Methods and Known Limitations

## Measurement Methodology

1. **Subword and Lexicon Independence**
   - Tokenization fertility (subwords per whitespace word), byte-fallback rate, BPE comparison, and glossary fragmentation are evaluated via `manytongues vocab eval` prior to and independently of neural inference.
2. **Held-Out Model Evaluation**
   - All splits (`train`, `dev`, `test`, `unseen_test`) are frozen and SHA-256 hashed before vocabulary fitting or optimizer step 1.
   - Evaluation runs corpus BLEU-4, chrF++, TER, numeric preservation, Expected Calibration Error (ECE), Brier score, and paired bootstrap resampling (1,000 resamples) over identical held-out records across three multilingual random seeds (`17`, `42`, `99`), bilingual baselines, and a character 3-gram Jaccard Translation Memory baseline.
3. **Runtime Telemetry**
   - Per-request latency (ms), source/target token counts, encoder/decoder step counts, and FP32/INT8 parameter memory footprint are measured directly in the Rust runtime (`TranslationMetrics` and `MemoryFootprintReport`).

## Known Limitations and Unfavorable Cases

- **Compact Model Capacity and Training Budget**: Training a 4-layer encoder-decoder Transformer (`d_model=192`, ~4.4M parameters) from random initialization on ~60k multi-pair OPUS sentences within single-host Apple Silicon limits produces substantially lower absolute BLEU/chrF++ than large pretrained multi-billion-parameter models, especially on morphologically complex and low-resource directions (`mar_Deva`, `pes_Arab`, `swh_Latn`).
- **Pivot Error Compounding**: Two-hop routes (`src -> eng_Latn -> tgt`) compound intermediate decoder errors and drop inflectional cues (such as grammatical gender or case) when passing through English. Confidence scores on pivot paths are explicitly discounted (`hop_decay = 0.86`).
- **Unseen Scripts (`ben_Beng`)**: Byte-fallback tokenization eliminates `<unk>` failures and preserves exact byte round-tripping, but an unseen script with zero training pairs cannot generalize semantically; the router rejects high-confidence output and enforces `unsupported` or capped `unvalidated_preview` status.
- **Literal vs Natural Idioms**: Low-capacity encoder-decoder training favors literal lexical transfer over idiomatic phrasing; these occurrences are surfaced under `IdiomLiteralism` and `LiteralVsNatural` in the error taxonomy.
