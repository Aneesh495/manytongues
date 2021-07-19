//! Unicode normalization (UAX #15), script classification, code-switch span segmentation,
//! reversible numeric/brand/entity placeholders, and cross-script transliteration.

pub mod normalize;
pub mod placeholders;
pub mod script;
pub mod translit;

pub use normalize::{normalize_for_script, normalize_text, NormalizationForm};
pub use placeholders::{
    extract_placeholders, rehydrate_placeholders, verify_placeholder_integrity, ExtractionOutput,
    PlaceholderIntegrityReport, PlaceholderMap,
};
pub use script::{
    classify_char_script, profile_scripts, segment_code_switch, split_sentences, ScriptProfileSummary,
};
pub use translit::{apply_transliteration_policy, transliterate_to_latin, transliterate_latin_to_script};
