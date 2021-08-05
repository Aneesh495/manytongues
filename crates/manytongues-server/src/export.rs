//! Provenance-preserving exporters (JSONL, TMX 1.4b, TSV, and Markdown).

use manytongues_spec::{ExportFormat, TranslationResult};

/// Renders a translation result (with full segment alignments, provenance, and revisions)
/// into the requested downloadable format.
pub fn render_export(res: &TranslationResult, format: ExportFormat) -> (String, &'static str) {
    match format {
        ExportFormat::Jsonl => {
            let mut out = String::new();
            if let Ok(header) = serde_json::to_string(&res.provenance) {
                out.push_str(&header);
                out.push('\n');
            }
            for seg in &res.segments {
                if let Ok(line) = serde_json::to_string(seg) {
                    out.push_str(&line);
                    out.push('\n');
                }
            }
            (out, "application/x-ndjson; charset=utf-8")
        }
        ExportFormat::Tsv => {
            let mut out = String::from(
                "index\tsource_lang\ttarget_lang\troute_status\tconfidence\tsource_text\ttarget_text\tsource_sha256\n",
            );
            for seg in &res.segments {
                out.push_str(&format!(
                    "{}\t{}\t{}\t{:?}\t{:.3}\t{}\t{}\t{}\n",
                    seg.index,
                    res.detected_source_lang,
                    res.target_lang,
                    seg.route_used.status,
                    seg.confidence,
                    sanitize_tsv(&seg.source_text),
                    sanitize_tsv(&seg.target_text),
                    res.provenance.source_sha256,
                ));
            }
            (out, "text/tab-separated-values; charset=utf-8")
        }
        ExportFormat::Tmx => {
            let mut out = String::from(
                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<tmx version=\"1.4\">\n  <header creationtool=\"manytongues\" creationtoolversion=\"0.1.0\" datatype=\"plaintext\" segtype=\"sentence\" srclang=\"",
            );
            out.push_str(res.detected_source_lang.as_str());
            out.push_str("\">\n");
            out.push_str(&format!(
                "    <prop type=\"model_id\">{}</prop>\n    <prop type=\"source_sha256\">{}</prop>\n  </header>\n  <body>\n",
                xml_escape(&res.provenance.model_id),
                xml_escape(&res.provenance.source_sha256),
            ));
            for seg in &res.segments {
                out.push_str("    <tu>\n");
                out.push_str(&format!(
                    "      <tuv xml:lang=\"{}\"><seg>{}</seg></tuv>\n",
                    xml_escape(res.detected_source_lang.as_str()),
                    xml_escape(&seg.source_text),
                ));
                out.push_str(&format!(
                    "      <tuv xml:lang=\"{}\"><seg>{}</seg></tuv>\n",
                    xml_escape(res.target_lang.as_str()),
                    xml_escape(&seg.target_text),
                ));
                out.push_str("    </tu>\n");
            }
            out.push_str("  </body>\n</tmx>\n");
            (out, "application/xml; charset=utf-8")
        }
        ExportFormat::Markdown => {
            let mut out = format!(
                "# ManyTongues Translation Export\n\n- Request ID: `{}`\n- Source: `{}` (confidence {:.2})\n- Target: `{}`\n- Status: `{:?}` (confidence {:.2})\n- Model: `{}` (`{}`)\n- Source SHA-256: `{}`\n\n## Aligned Segments\n\n| # | Source | Translation | Confidence |\n| --- | --- | --- | --- |\n",
                res.request_id,
                res.detected_source_lang,
                res.source_detection_confidence,
                res.target_lang,
                res.status,
                res.confidence,
                res.provenance.model_id,
                res.provenance.model_sha256,
                res.provenance.source_sha256,
            );
            for seg in &res.segments {
                out.push_str(&format!(
                    "| {} | {} | {} | {:.2} |\n",
                    seg.index + 1,
                    seg.source_text.replace('|', "\\|"),
                    seg.target_text.replace('|', "\\|"),
                    seg.confidence,
                ));
            }
            if !res.provenance.revisions.is_empty() {
                out.push_str("\n## Revision Provenance\n\n");
                for rev in &res.provenance.revisions {
                    out.push_str(&format!(
                        "- Rev {} (seg {}, editor `{}`): `{}` -> `{}` (`{}`)\n",
                        rev.revision,
                        rev.segment_index,
                        rev.editor,
                        rev.previous_text,
                        rev.updated_text,
                        rev.entry_sha256,
                    ));
                }
            }
            (out, "text/markdown; charset=utf-8")
        }
    }
}

fn sanitize_tsv(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
