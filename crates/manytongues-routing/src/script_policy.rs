//! Per-pair transliteration, numeral localization, and punctuation rendering policy resolver.

use manytongues_spec::{LanguageId, ScriptCode, TransliterationPolicy};
use manytongues_unicode::{NumeralPolicy, PunctuationPolicy};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairRenderingPolicy {
    pub target_script: ScriptCode,
    pub transliteration: TransliterationPolicy,
    pub numerals: NumeralPolicy,
    pub punctuation: PunctuationPolicy,
}

/// Resolves safe rendering defaults for any `(source -> target)` pair.
pub fn resolve_pair_rendering_policy(
    tgt_lang: &LanguageId,
    explicit_translit: Option<TransliterationPolicy>,
    localize_digits: bool,
) -> PairRenderingPolicy {
    let sc = tgt_lang.script();
    let transliteration = explicit_translit.unwrap_or_else(|| {
        if !sc.is_launch_supported() {
            TransliterationPolicy::FallbackOnly
        } else if sc == ScriptCode::Latn {
            TransliterationPolicy::Never
        } else {
            TransliterationPolicy::DualDisplay
        }
    });

    let numerals = if localize_digits {
        NumeralPolicy::LocalizeTargetDigits
    } else {
        NumeralPolicy::PreserveSourceDigits
    };

    PairRenderingPolicy {
        target_script: sc,
        transliteration,
        numerals,
        punctuation: PunctuationPolicy::LocalizeTargetTypographic,
    }
}
