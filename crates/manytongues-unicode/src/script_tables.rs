//! Script metadata tables, combining range checks, and typography compatibility profiles.

use manytongues_spec::ScriptCode;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ScriptTypographicSpec {
    pub script: ScriptCode,
    pub unicode_block: &'static str,
    pub sentence_terminators: &'static [char],
    pub decimal_separator: char,
    pub preserves_zwj: bool,
    pub supports_case: bool,
}

/// Returns the explicit typographic and segmentation profile for a writing system.
pub fn script_typographic_spec(script: ScriptCode) -> ScriptTypographicSpec {
    match script {
        ScriptCode::Latn => ScriptTypographicSpec {
            script,
            unicode_block: "U+0000..U+024F",
            sentence_terminators: &['.', '!', '?'],
            decimal_separator: '.',
            preserves_zwj: false,
            supports_case: true,
        },
        ScriptCode::Cyrl => ScriptTypographicSpec {
            script,
            unicode_block: "U+0400..U+052F",
            sentence_terminators: &['.', '!', '?'],
            decimal_separator: ',',
            preserves_zwj: false,
            supports_case: true,
        },
        ScriptCode::Arab => ScriptTypographicSpec {
            script,
            unicode_block: "U+0600..U+06FF",
            sentence_terminators: &['.', '؟', '!'],
            decimal_separator: '٫',
            preserves_zwj: true,
            supports_case: false,
        },
        ScriptCode::Deva => ScriptTypographicSpec {
            script,
            unicode_block: "U+0900..U+097F",
            sentence_terminators: &['।', '॥', '?', '!'],
            decimal_separator: '.',
            preserves_zwj: true,
            supports_case: false,
        },
        ScriptCode::Grek => ScriptTypographicSpec {
            script,
            unicode_block: "U+0370..U+03FF",
            sentence_terminators: &['.', ';', '!'],
            decimal_separator: ',',
            preserves_zwj: false,
            supports_case: true,
        },
        _ => ScriptTypographicSpec {
            script,
            unicode_block: "Other",
            sentence_terminators: &['.', '!', '?'],
            decimal_separator: '.',
            preserves_zwj: true,
            supports_case: false,
        },
    }
}
