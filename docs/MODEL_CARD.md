# ManyTongues Model Card

- Architecture: Pre-RMSNorm Multilingual Encoder-Decoder Transformer with tied embeddings
- Vocabulary SHA-256: `46ccba450848abad15abdcbe3fdd53063f5ae8111b36d5f4855848277b2f33cb`
- Split Manifest SHA-256: `1372292184ca0a948c9e3b6a5e3bb053fc68973f4f068283d5dc9b920244009a`

## Trained Multilingual Seeds

| Model ID | Seed | Params | Steps | Back-Trans Added | Final Train Loss | Dev Loss | Wall (s) |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `manytongues-multi-seed17` | 17 | 3,222,112 | 1000 | 242 | 5.6040 | 5.4172 | 183.5 |
| `manytongues-multi-seed42` | 42 | 3,222,112 | 1000 | 286 | 5.4981 | 5.3889 | 168.82 |
| `manytongues-multi-seed99` | 99 | 3,222,112 | 1000 | 275 | 5.4946 | 5.4094 | 206.52 |
