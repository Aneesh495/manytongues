//! Unicode normalization (UAX #15), script classification, code-switch span segmentation,
//! reversible numeric/brand/entity placeholders, bidi isolation, confusables, and transliteration.

pub mod arabic_shaping;
pub mod bidi;
pub mod bidi_rules;
pub mod casing;
pub mod confusables;
pub mod diacritics;
pub mod grapheme;
pub mod indic_syllables;
pub mod locale_format;
pub mod morphology;
pub mod morphology_table;
pub mod normalize;
pub mod orthography_repair;
pub mod placeholders;
pub mod punctuation;
pub mod script;
pub mod script_block_info;
pub mod script_matrix_rules;
pub mod script_profiles;
pub mod script_tables;
pub mod translit;
pub mod translit_rev;
pub mod translit_table;
pub mod unicode_tables_ext;

pub use arabic_shaping::{
    analyze_arabic_contextual_forms, audit_arabic_shaping, classify_arabic_joining,
    fold_presentation_forms_basic, ArabicJoiningType, ArabicShapingAudit, ArabicShapingToken,
    ContextualForm,
};
pub use bidi::{analyze_bidi_runs, classify_bidi_char, strip_bidi_controls, wrap_bidi_isolates, BidiClass, BidiRun};
pub use bidi_rules::{audit_bidi_balance, bidi_mirrored_pair, repair_bidi_isolates, BidiBalanceReport};
pub use casing::{apply_target_casing, normalize_greek_final_sigma};
pub use confusables::{confusable_char_skeleton, detect_confusables, skeleton_fold, ConfusableFinding};
pub use diacritics::strip_diacritics_for_lookup;
pub use grapheme::{grapheme_count, grapheme_slices, truncate_graphemes, GraphemeSlice};
pub use indic_syllables::{
    audit_indic_orthography, classify_devanagari_char, segment_devanagari_aksharas,
    DevanagariCharRole, DevanagariSyllable, IndicOrthographyAudit,
};
pub use locale_format::{convert_numerals, format_quantity_for_locale, NumeralPolicy};
pub use morphology::{analyze_word_morphology, split_german_compound, MorphAnalysis};
pub use morphology_table::{extract_content_stems, stem_word_multilingual, MorphStemResult};
pub use normalize::{normalize_for_script, normalize_text, NormalizationForm};
pub use orthography_repair::{repair_clitic_spacing, repair_spacing_punctuation, OrthographyRepairReport};
pub use placeholders::{
    extract_placeholders, rehydrate_placeholders, verify_placeholder_integrity, ExtractionOutput,
    PlaceholderIntegrityReport, PlaceholderMap,
};
pub use punctuation::{localize_punctuation, PunctuationPolicy};
pub use script::{
    classify_char_script, profile_scripts, segment_code_switch, split_sentences, ScriptProfileSummary,
};
pub use script_block_info::{
    inspect_unicode_blocks, is_combining_or_mark, primary_block_for_script, unicode_block_name,
    UnicodeBlockSummary,
};
pub use script_matrix_rules::{audit_numeric_and_currency_parity, EntityParityReport};
pub use script_profiles::{
    audit_orthographic_compliance, normalize_language_numerals, orthographic_profile,
    OrthographicComplianceReport, OrthographicProfile,
};
pub use script_tables::{script_typographic_spec, ScriptTypographicSpec};
pub use translit::{apply_transliteration_policy, transliterate_to_latin, transliterate_latin_to_script};
pub use translit_rev::{compose_latin_to_target_script, latin_to_arabic, latin_to_devanagari, latin_to_greek};
pub use translit_table::{romanize_with_table, TransliterationTrace};
pub use unicode_tables_ext::{
    convert_decimal_grouping, fold_cyrillic_lookup, fold_polytonic_greek, NormalizationDelta,
};
