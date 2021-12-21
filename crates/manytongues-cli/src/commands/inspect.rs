//! CLI inspector for Unicode normalization, UAX #9 bidi runs, grapheme clusters,
//! homoglyph/confusable detection, and morphological decomposition.

use manytongues_spec::{LanguageId, Result};
use manytongues_unicode::{
    analyze_bidi_runs, analyze_word_morphology, detect_confusables, grapheme_slices,
    normalize_for_script, profile_scripts, segment_code_switch, transliterate_to_latin,
};

pub fn run_inspect_command(
    text: &str,
    lang: &str,
    brands: &[String],
) -> Result<()> {
    let lid = LanguageId::parse(lang)?;
    let script = lid.script();
    let prof = profile_scripts(text);
    let norm = normalize_for_script(text, script);
    let graphemes = grapheme_slices(&norm);
    let bidi = analyze_bidi_runs(&norm, script.direction());
    let spans = segment_code_switch(&norm, script, brands);
    let confusables = detect_confusables(&norm, brands);
    let translit = transliterate_to_latin(&norm, script);
    let morphs: Vec<_> = norm
        .split_whitespace()
        .map(|w| analyze_word_morphology(w, &lid))
        .collect();

    let payload = serde_json::json!({
        "language": lid,
        "script_profile": prof,
        "normalized": norm,
        "grapheme_count": graphemes.len(),
        "bidi_runs": bidi,
        "code_switch_spans": spans,
        "confusables": confusables,
        "transliterated_latin": translit,
        "morphology": morphs,
    });
    println!("{}", serde_json::to_string_pretty(&payload).unwrap());
    Ok(())
}
