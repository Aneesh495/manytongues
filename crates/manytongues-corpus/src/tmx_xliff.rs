//! TMX 1.4b and XLIFF 2.0 parallel localization XML importer for external translation memories.

use manytongues_spec::{DomainHint, ErrorCode, LanguageId, ManyTonguesError, Result};

use crate::io::ParallelRecord;

/// Parses translation units (`<tu>`) from a TMX 1.4b XML document into `ParallelRecord` rows.
pub fn parse_tmx_records(
    xml: &str,
    corpus_id: &str,
    license: &str,
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
) -> Result<Vec<ParallelRecord>> {
    if !xml.contains("<tmx") {
        return Err(ManyTonguesError::new(
            ErrorCode::InvalidConfig,
            "Input does not contain a <tmx> root element",
        ));
    }

    let mut records = Vec::new();
    let mut cursor = 0usize;
    let mut idx = 0usize;

    while let Some(tu_start) = xml[cursor..].find("<tu") {
        let abs_start = cursor + tu_start;
        let Some(tu_end_rel) = xml[abs_start..].find("</tu>") else {
            break;
        };
        let tu_block = &xml[abs_start..abs_start + tu_end_rel + 5];
        cursor = abs_start + tu_end_rel + 5;

        let segs = extract_tuv_segments(tu_block);
        let mut src_seg: Option<String> = None;
        let mut tgt_seg: Option<String> = None;

        for (lang_attr, text) in segs {
            let norm_attr = lang_attr.to_lowercase();
            if norm_attr.starts_with(src_lang.iso639_3())
                || norm_attr.starts_with(&src_lang.0.to_lowercase())
                || norm_attr == "en" && src_lang.iso639_3() == "eng"
            {
                src_seg = Some(text);
            } else if norm_attr.starts_with(tgt_lang.iso639_3())
                || norm_attr.starts_with(&tgt_lang.0.to_lowercase())
                || norm_attr == "es" && tgt_lang.iso639_3() == "spa"
                || norm_attr == "fr" && tgt_lang.iso639_3() == "fra"
            {
                tgt_seg = Some(text);
            }
        }

        if let (Some(s), Some(t)) = (src_seg, tgt_seg) {
            records.push(ParallelRecord {
                id: format!("{corpus_id}:tmx:{idx}"),
                corpus_id: corpus_id.to_string(),
                license: license.to_string(),
                domain: DomainHint::General,
                source_lang: src_lang.clone(),
                target_lang: tgt_lang.clone(),
                source_text: unescape_xml(&s),
                target_text: unescape_xml(&t),
                doc_id: None,
                segment_index: idx,
                is_back_translated: false,
            });
            idx += 1;
        }
    }

    Ok(records)
}

/// Parses `<unit>` / `<segment>` source-target pairs from XLIFF 2.0 XML documents.
pub fn parse_xliff_records(
    xml: &str,
    corpus_id: &str,
    license: &str,
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
) -> Result<Vec<ParallelRecord>> {
    if !xml.contains("<xliff") {
        return Err(ManyTonguesError::new(
            ErrorCode::InvalidConfig,
            "Input does not contain an <xliff> root element",
        ));
    }

    let mut records = Vec::new();
    let mut cursor = 0usize;
    let mut idx = 0usize;

    while let Some(seg_start) = xml[cursor..].find("<segment") {
        let abs_start = cursor + seg_start;
        let Some(seg_end_rel) = xml[abs_start..].find("</segment>") else {
            break;
        };
        let block = &xml[abs_start..abs_start + seg_end_rel + 10];
        cursor = abs_start + seg_end_rel + 10;

        if let (Some(src), Some(tgt)) = (
            extract_inner_tag(block, "source"),
            extract_inner_tag(block, "target"),
        ) {
            let s = unescape_xml(src.trim());
            let t = unescape_xml(tgt.trim());
            if !s.is_empty() && !t.is_empty() {
                records.push(ParallelRecord {
                    id: format!("{corpus_id}:xliff:{idx}"),
                    corpus_id: corpus_id.to_string(),
                    license: license.to_string(),
                    domain: DomainHint::Technical,
                    source_lang: src_lang.clone(),
                    target_lang: tgt_lang.clone(),
                    source_text: s,
                    target_text: t,
                    doc_id: None,
                    segment_index: idx,
                    is_back_translated: false,
                });
                idx += 1;
            }
        }
    }

    Ok(records)
}

fn extract_tuv_segments(tu_block: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some(tuv_start) = tu_block[pos..].find("<tuv") {
        let abs = pos + tuv_start;
        let Some(tuv_end_rel) = tu_block[abs..].find("</tuv>") else {
            break;
        };
        let tuv = &tu_block[abs..abs + tuv_end_rel + 6];
        pos = abs + tuv_end_rel + 6;
        let lang = extract_lang_attr(tuv).unwrap_or_default();
        if let Some(seg) = extract_inner_tag(tuv, "seg") {
            out.push((lang, seg.trim().to_string()));
        }
    }
    out
}

fn extract_lang_attr(tag: &str) -> Option<String> {
    let open_end = tag.find('>')?;
    let head = &tag[..open_end];
    for key in ["xml:lang=\"", "lang=\""] {
        if let Some(idx) = head.find(key) {
            let rest = &head[idx + key.len()..];
            if let Some(q) = rest.find('"') {
                return Some(rest[..q].to_string());
            }
        }
    }
    None
}

fn extract_inner_tag<'a>(block: &'a str, tag_name: &str) -> Option<&'a str> {
    let open_pat = format!("<{tag_name}");
    let close_pat = format!("</{tag_name}>");
    let start = block.find(&open_pat)?;
    let gt = block[start..].find('>')? + start + 1;
    let end = block[gt..].find(&close_pat)? + gt;
    Some(&block[gt..end])
}

fn unescape_xml(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}
