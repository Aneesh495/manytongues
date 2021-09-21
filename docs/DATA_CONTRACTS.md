# ManyTongues Data Contracts

All configuration files, serialized vocabularies, model weights, split manifests, and evaluation bundles carry explicit schema version identifiers and are validated before mutating state or executing inference.

## Versioned Schema Identifiers

| Artifact | Schema Version | Integrity Check | Producer |
| --- | --- | --- | --- |
| Runtime / Training Config | `manytongues.config.v1` | Bounds validation (`validate()`) | `manytongues-spec` |
| Language & Script Registry | `manytongues.registry.v1` | `<iso639-3>_<Script>` + script check | `manytongues-spec` |
| Subword Vocabulary (`.mtvoc`) | `manytongues.vocab.v1` | Canonical SHA-256 over pieces & log-probs | `manytongues-vocab` |
| Binary Model Weights (`.mtw`) | `manytongues.weights.v1` | `MTW1` magic + payload SHA-256 | `manytongues_ml` / `manytongues-infer` |
| Split Manifest | `manytongues.splits.v1` | Per-split SHA-256 + `leakage_checked` | `manytongues-corpus` |
| Capability Matrix | `manytongues.matrix.v1` | Per-cell route status & ceiling check | `manytongues-cli` / `verifier.py` |
| Evidence Bundle | `manytongues.evidence.v1` | Canonical SHA-256 + independent recomputation | `manytongues-eval` |

## Translation Request Contract (`POST /api/v1/translate`)

```json
{
  "text": "NovaCore v2.4 reduces inference latency by 34.5% across 12 shards.",
  "source_lang": null,
  "target_lang": "fra_Latn",
  "style": "technical",
  "domain": "product_note",
  "route_mode": "compare_direct_and_pivot",
  "glossary": [
    {
      "id": "g1",
      "source_term": "shards",
      "target_term": "partitions",
      "case_sensitive": false,
      "protected_brand": false
    }
  ],
  "protected_brands": ["NovaCore"],
  "carryover_context": []
}
```

## Route Status and Confidence Ceilings

| Status | Meaning | Max Confidence |
| --- | --- | --- |
| `validated_direct` | Direct trained & evaluated pair | `1.00` |
| `validated_pivot` | Multi-hop route via validated hub (`eng_Latn`) | `0.90` |
| `pivot_degraded` | Pivot route with compounded confidence below threshold | `0.72` |
| `unvalidated_preview` | Zero-shot or reserved-language preview (explicitly flagged) | `0.45` |
| `abstained_low_confidence` | Input too ambiguous or low margin | `0.25` |
| `unsupported` | Blocked unseen script or disabled direction | `0.00` |

## Export Provenance Formats

- **JSONL (`?format=jsonl`)**: Line 1 emits `ProvenanceRecord` (`source_sha256`, `model_sha256`, `vocab_sha256`, `revisions`); subsequent lines emit `AlignedSegment` records.
- **TMX 1.4b (`?format=tmx`)**: Standard XML translation memory with `<prop type="source_sha256">` and `<tu>/<tuv>` aligned segments.
- **TSV (`?format=tsv`)**: Tab-separated table containing segment index, language IDs, route status, confidence, source, target, and `source_sha256`.
- **Markdown (`?format=markdown`)**: Human-readable aligned table accompanied by the cryptographic revision audit log.
