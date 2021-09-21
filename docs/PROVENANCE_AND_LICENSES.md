# Provenance and Licenses

ManyTongues enforces source-permission tracking in `crates/manytongues-corpus/src/license.rs` before any external corpus enters preprocessing or training.

## Upstream Parallel Corpora

| Corpus ID | Upstream Source | Revision | License | Domain |
| --- | --- | --- | --- | --- |
| `opus_tatoeba_v2023_04_12` | OPUS Tatoeba (`object.pouta.csc.fi/OPUS-Tatoeba/v2023-04-12`) | `v2023-04-12` | `CC-BY 2.0 FR` | Conversational |
| `opus_wikimedia_v20230407` | OPUS Wikimedia (`object.pouta.csc.fi/OPUS-wikimedia/v20230407`) | `v20230407` | `CC-BY-SA 3.0` | Encyclopedic |
| `manytongues_synthetic_fixture` | Local deterministic regression suite | `v1` | `MIT` | Product note / Technical |

## Primary Technical References

- FLORES+ Benchmark: `https://github.com/openlanguagedata/flores`
- OPUS Corpus Catalogue: `https://opus.nlpl.eu/`
- SentencePiece Subword Regularization and Unigram LM: `https://arxiv.org/abs/1808.06226`
- Unicode Normalization Forms (UAX #15): `https://www.unicode.org/reports/tr15/`

## Weight and Artifact Redistribution Policy

All neural weights (`models/*.mtw`) and subword vocabularies (`models/*.mtvoc`) are trained strictly from random initialization on the above rights-cleared datasets. No third-party pretrained checkpoints, scraped proprietary API outputs, or unlicensed datasets are bundled or used during training or evaluation. Raw intermediate archives are deleted after checksum recording in `data/processed/corpus_provenance.json`.
