//! Structure-preserving Markdown and subtitle (SRT/VTT) translation helpers for HTTP routes.

use manytongues_corpus::{
    parse_markdown_blocks, parse_subtitles, reconstruct_markdown, render_subtitles,
};
use manytongues_infer::TranslationEngine;
use manytongues_spec::{DomainHint, GlossaryRule, Result, RouteMode, StyleHint, TranslationRequest};

/// Translates prose/heading/list blocks inside a Markdown document while preserving
/// code fences, YAML frontmatter, and markdown formatting prefixes verbatim.
pub fn translate_markdown_document(
    engine: &TranslationEngine,
    markdown: &str,
    source_lang: Option<String>,
    target_lang: &str,
    style: StyleHint,
    glossary: &[GlossaryRule],
    protected_brands: &[String],
) -> Result<(String, usize)> {
    let mut blocks = parse_markdown_blocks(markdown);
    let mut translated_blocks = 0usize;

    for blk in &mut blocks {
        if !blk.translatable || blk.content.trim().is_empty() {
            continue;
        }
        let req = TranslationRequest {
            text: blk.content.clone(),
            source_lang: source_lang.clone(),
            target_lang: target_lang.to_string(),
            style,
            domain: DomainHint::Technical,
            route_mode: RouteMode::Auto,
            transliteration_policy: None,
            glossary: glossary.to_vec(),
            protected_brands: protected_brands.to_vec(),
            carryover_context: vec![],
        };
        let res = engine.translate(&req)?;
        blk.content = res.translation;
        translated_blocks += 1;
    }

    Ok((reconstruct_markdown(&blocks), translated_blocks))
}

/// Translates SRT or WebVTT subtitles while preserving cue numbers and millisecond timecodes.
pub fn translate_subtitle_document(
    engine: &TranslationEngine,
    raw_subtitles: &str,
    source_lang: Option<String>,
    target_lang: &str,
    glossary: &[GlossaryRule],
    protected_brands: &[String],
) -> Result<(String, usize)> {
    let (is_vtt, mut cues) = parse_subtitles(raw_subtitles);
    let mut translated_cues = 0usize;

    for cue in &mut cues {
        let joined = cue.text_lines.join(" ");
        if joined.trim().is_empty() {
            continue;
        }
        let req = TranslationRequest {
            text: joined,
            source_lang: source_lang.clone(),
            target_lang: target_lang.to_string(),
            style: StyleHint::Concise,
            domain: DomainHint::Conversational,
            route_mode: RouteMode::Auto,
            transliteration_policy: None,
            glossary: glossary.to_vec(),
            protected_brands: protected_brands.to_vec(),
            carryover_context: vec![],
        };
        let res = engine.translate(&req)?;
        cue.text_lines = vec![res.translation];
        translated_cues += 1;
    }

    Ok((render_subtitles(is_vtt, &cues), translated_cues))
}
