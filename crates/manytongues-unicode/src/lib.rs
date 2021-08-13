//! Unicode normalization (UAX #15), script classification, code-switch span segmentation,
//! reversible numeric/brand/entity placeholders, bidi isolation, confusables, and transliteration.

pub mod bidi;
pub mod confusables;
pub mod locale_format;
pub mod morphology;
pub mod normalize;
pub mod placeholders;
pub mod script;
pub mod translit;

pub use bidi::{analyze_bidi_runs, classify_bidi_char, strip_bidi_controls, wrap_bidi_isolates, BidiClass, BidiRun};
pub use confusables::{confusable_char_skeleton, detect_confusables, skeleton_fold, ConfusableFinding};
pub use locale_format::{convert_numerals, format_quantity_for_locale, NumeralPolicy};
pub use morphology::{analyze_word_morphology, split_german_compound, MorphAnalysis};
pub use normalize::{normalize_for_script, normalize_text, NormalizationForm};
pub use placeholders::{
    extract_placeholders, rehydrate_placeholders, verify_placeholder_integrity, ExtractionOutput,
    PlaceholderIntegrityReport, PlaceholderMap,
};
pub use script::{
    classify_char_script, profile_scripts, segment_code_switch, split_sentences, ScriptProfileSummary,
};
pub use translit::{apply_transliteration_policy, transliterate_to_latin, transliterate_latin_to_script};
