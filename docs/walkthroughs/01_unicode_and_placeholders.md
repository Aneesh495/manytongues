# Walkthrough 01: Unicode Front End, Reversible Placeholders, and Code-Switch Preservation

This walkthrough traces how a mixed-script product note moves from raw UTF-8 input through normalization, bidi analysis, code-switch segmentation, reversible placeholder extraction, and post-decode verification.

## Pipeline Trace

1. **Script-Aware Normalization** ([normalize.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-unicode/src/normalize.rs))
   - `normalize_for_script` selects `NFKC` for Latin and Cyrillic scripts and `NFC` for Arabic, Devanagari, and Greek scripts so joiners (ZWJ/ZWNJ) remain intact while BOM/soft-hyphens and Arabic tatweel are removed.
2. **Homoglyph and Confusable Inspection** ([confusables.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-unicode/src/confusables.rs))
   - `detect_confusables` folds Cyrillic and Greek visual lookalikes into an ASCII skeleton and flags mixed-script spoofing inside protected brand names before translation.
3. **Code-Switch Segmentation and Bidi Isolation** ([script.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-unicode/src/script.rs), [bidi.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-unicode/src/bidi.rs))
   - `segment_code_switch` splits the sentence into contiguous typed `SegmentSpan` entries (`NativeText`, `CodeSwitchForeign`, `NumericQuantity`, `CurrencyUnit`, `ProtectedBrand`, `UrlOrEmail`, `CodeIdentifier`).
   - `wrap_bidi_isolates` protects LTR brand or numeric spans embedded inside RTL Arabic or Persian sentences.
4. **Placeholder Extraction and 1:1 Beam Conservation** ([placeholders.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-unicode/src/placeholders.rs), [beam.rs](file:///Users/aneeshkrishna/.gemini/antigravity/scratch/manytongues/crates/manytongues-infer/src/beam.rs))
   - `extract_placeholders` replaces protected surfaces with `⟦BRAND:0⟧`, `⟦UNIT:1⟧`, and `⟦EMAIL:2⟧`.
   - During decoding, `decode_beam` masks unrequested `⟦...⟧` symbols and masks already-emitted placeholders so each slot appears at most once.
   - `rehydrate_placeholders` restores the original surface strings and fills `PlaceholderIntegrityReport`.

## Verification

Run the front-end regression suite:

```bash
cargo test -p manytongues-unicode
```
