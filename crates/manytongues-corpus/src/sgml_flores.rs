//! WMT/FLORES SGML testset and paired TSV importer with document boundary
//! (`<doc docid="...">`) and segment ID tracking for leakage-safe benchmarks.

use manytongues_spec::{DomainHint, ErrorCode, LanguageId, ManyTonguesError, Result};
use serde::{Deserialize, Serialize};

use crate::io::ParallelRecord;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SgmlSegment {
    pub doc_id: String,
    pub seg_id: usize,
    pub text: String,
}

/// Parses `<doc docid="..."> ... <seg id="k">text</seg> ... </doc>` WMT-style SGML files,
/// supporting both multi-line and single-line tag layouts.
pub fn parse_wmt_sgml(raw: &str) -> Result<Vec<SgmlSegment>> {
    let mut segments = Vec::new();
    let mut current_doc = "doc_0".to_string();
    let mut pos = 0usize;

    while pos < raw.len() {
        let rest = &raw[pos..];
        let next_doc = rest.find("<doc ").or_else(|| rest.find("<DOC "));
        let next_seg = rest.find("<seg").or_else(|| rest.find("<SEG"));

        match (next_doc, next_seg) {
            (Some(d), s) if s.map(|sv| d < sv).unwrap_or(true) => {
                if let Some(gt) = rest[d..].find('>') {
                    let header = &rest[d..d + gt + 1];
                    if let Some(id) = extract_xml_attr(header, "docid").or_else(|| extract_xml_attr(header, "id")) {
                        current_doc = id;
                    }
                    pos += d + gt + 1;
                } else {
                    break;
                }
            }
            (_, Some(s)) => {
                let after_seg = &rest[s..];
                let Some(gt_rel) = after_seg.find('>') else {
                    break;
                };
                let close_rel = after_seg[gt_rel + 1..]
                    .find("</seg>")
                    .or_else(|| after_seg[gt_rel + 1..].find("</SEG>"));
                let Some(c_rel) = close_rel else {
                    pos += s + gt_rel + 1;
                    continue;
                };
                let tag_header = &after_seg[..gt_rel + 1];
                let seg_id = extract_xml_attr(tag_header, "id")
                    .and_then(|v| v.parse::<usize>().ok())
                    .unwrap_or(segments.len() + 1);
                let inner = decode_basic_entities(after_seg[gt_rel + 1..gt_rel + 1 + c_rel].trim());
                if !inner.is_empty() {
                    segments.push(SgmlSegment {
                        doc_id: current_doc.clone(),
                        seg_id,
                        text: inner,
                    });
                }
                pos += s + gt_rel + 1 + c_rel + 6;
            }
            _ => break,
        }
    }
    if segments.is_empty() {
        return Err(ManyTonguesError::new(
            ErrorCode::InvalidConfig,
            "No <seg> elements parsed from SGML document",
        ));
    }
    Ok(segments)
}

/// Pairs source and reference WMT SGML documents into canonical `ParallelRecord` entries.
pub fn pair_sgml_documents(
    src_sgml: &str,
    tgt_sgml: &str,
    corpus_id: &str,
    license: &str,
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
    domain: DomainHint,
) -> Result<Vec<ParallelRecord>> {
    let src_segs = parse_wmt_sgml(src_sgml)?;
    let tgt_segs = parse_wmt_sgml(tgt_sgml)?;
    if src_segs.len() != tgt_segs.len() {
        return Err(ManyTonguesError::new(
            ErrorCode::InvalidConfig,
            format!(
                "SGML length mismatch: {} source segments vs {} target segments",
                src_segs.len(),
                tgt_segs.len()
            ),
        ));
    }
    Ok(src_segs
        .into_iter()
        .zip(tgt_segs)
        .enumerate()
        .map(|(i, (s, t))| ParallelRecord {
            id: format!("{corpus_id}_{}_{}_{}", src_lang, tgt_lang, i),
            corpus_id: corpus_id.to_string(),
            license: license.to_string(),
            domain,
            source_lang: src_lang.clone(),
            target_lang: tgt_lang.clone(),
            source_text: s.text,
            target_text: t.text,
            doc_id: Some(s.doc_id),
            segment_index: s.seg_id,
            is_back_translated: false,
        })
        .collect())
}

/// Parses FLORES-style parallel TSV lines (`id<TAB>src<TAB>tgt` or `src<TAB>tgt`).
pub fn parse_parallel_tsv(
    raw: &str,
    corpus_id: &str,
    license: &str,
    src_lang: &LanguageId,
    tgt_lang: &LanguageId,
    domain: DomainHint,
) -> Vec<ParallelRecord> {
    let mut records = Vec::new();
    for (idx, line) in raw.lines().enumerate() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = t.split('\t').collect();
        let (doc_id, src, tgt) = if cols.len() >= 3 {
            (Some(cols[0].trim().to_string()), cols[1].trim(), cols[2].trim())
        } else if cols.len() == 2 {
            (None, cols[0].trim(), cols[1].trim())
        } else {
            continue;
        };
        if !src.is_empty() && !tgt.is_empty() {
            records.push(ParallelRecord {
                id: format!("{corpus_id}_{}_{}_{}", src_lang, tgt_lang, idx),
                corpus_id: corpus_id.to_string(),
                license: license.to_string(),
                domain,
                source_lang: src_lang.clone(),
                target_lang: tgt_lang.clone(),
                source_text: src.to_string(),
                target_text: tgt.to_string(),
                doc_id,
                segment_index: idx,
                is_back_translated: false,
            });
        }
    }
    records
}

fn extract_xml_attr(tag: &str, attr: &str) -> Option<String> {
    let needle_dq = format!("{attr}=\"");
    if let Some(pos) = tag.find(&needle_dq) {
        let rest = &tag[pos + needle_dq.len()..];
        if let Some(end) = rest.find('"') {
            return Some(rest[..end].to_string());
        }
    }
    let needle_sq = format!("{attr}='");
    if let Some(pos) = tag.find(&needle_sq) {
        let rest = &tag[pos + needle_sq.len()..];
        if let Some(end) = rest.find('\'') {
            return Some(rest[..end].to_string());
        }
    }
    None
}

fn decode_basic_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_wmt_sgml_and_flores_tsv() {
        let src = r#"<doc docid="release_01"><seg id="1">Hello &amp; welcome.</seg><seg id="2">Latency fell 20%.</seg></doc>"#;
        let tgt = r#"<doc docid="release_01"><seg id="1">Bonjour &amp; bienvenue.</seg><seg id="2">La latence a baissé de 20%.</seg></doc>"#;
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let paired = pair_sgml_documents(src, tgt, "wmt_test", "CC-BY-4.0", &en, &fr, DomainHint::General).unwrap();
        assert_eq!(paired.len(), 2);
        assert_eq!(paired[0].source_text, "Hello & welcome.");
        assert_eq!(paired[0].doc_id.as_deref(), Some("release_01"));

        let tsv = "d1\tHello world\tBonjour monde\nd2\t12 shards\t12 partitions\n";
        let rows = parse_parallel_tsv(tsv, "flores_dev", "CC-BY-SA-4.0", &en, &fr, DomainHint::Encyclopedic);
        assert_eq!(rows.len(), 2);
    }
}
