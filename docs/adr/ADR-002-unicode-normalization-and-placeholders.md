# ADR-002: Script-Aware Unicode Normalization and Reversible Placeholder Extraction

## Status
Accepted

## Context
Mixed-script technical documents contain quantities, percentages, currencies, URLs, emails, inline code, and protected brand names alongside natural language. Blindly applying NFKC across all scripts or allowing a subword neural decoder to regenerate numbers introduces silent digit corruption and dropped entities.

## Decision
ManyTongues implements an explicit UAX #15 normalization engine (`crates/manytongues-unicode/src/normalize.rs`) applying NFKC to Latin and Cyrillic while preserving NFC and joiners (ZWJ/ZWNJ) for Arabic and Devanagari. Before subword encoding, `extract_placeholders` replaces numbers, units, brands, URLs, emails, and code tokens with typed reversible slots (`⟦NUM:k⟧`, `⟦UNIT:k⟧`, `⟦BRAND:k⟧`, `⟦URL:k⟧`, `⟦EMAIL:k⟧`, `⟦CODE:k⟧`) tracked in a `PlaceholderMap`. Post-decode rehydration verifies 1:1 token preservation.

## Consequences
- Exact numeric quantities and protected brand names survive translation intact across all five scripts.
- Dropped or duplicated placeholders are surfaced deterministically in `PlaceholderIntegrityReport` and penalized in beam search.
- Constrained beam decoding prevents unrequested placeholder hallucination and masks already emitted placeholder slots.
