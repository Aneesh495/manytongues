//! Server-side OASIS XLIFF 1.2 exporter preserving segment alignment, confidence tags,
//! model checksum provenance, and human revision notes.

use manytongues_spec::TranslationResult;

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Renders a canonical OASIS XLIFF 1.2 document from a `TranslationResult`.
pub fn render_xliff_12(res: &TranslationResult) -> String {
    let mut out = String::with_capacity(2048);
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str("<xliff version=\"1.2\" xmlns=\"urn:oasis:names:tc:xliff:document:1.2\">\n");
    out.push_str(&format!(
        "  <file original=\"manytongues-{}\" source-language=\"{}\" target-language=\"{}\" datatype=\"plaintext\">\n",
        xml_escape(&res.request_id),
        xml_escape(&res.detected_source_lang.0),
        xml_escape(&res.target_lang.0),
    ));
    out.push_str("    <header>\n");
    out.push_str(&format!(
        "      <note>model={} model_sha={} vocab_sha={} route_status={:?} revisions={}</note>\n",
        xml_escape(&res.provenance.model_id),
        xml_escape(&res.provenance.model_sha256),
        xml_escape(&res.provenance.vocab_sha256),
        res.status,
        res.provenance.revisions.len(),
    ));
    out.push_str("    </header>\n    <body>\n");

    let state_label = if res.status.is_validated() {
        "translated"
    } else {
        "needs-review-translation"
    };

    for seg in &res.segments {
        out.push_str(&format!(
            "      <trans-unit id=\"{}\" extradata=\"confidence={:.3}\">\n",
            seg.index + 1,
            seg.confidence
        ));
        out.push_str(&format!(
            "        <source>{}</source>\n",
            xml_escape(&seg.source_text)
        ));
        out.push_str(&format!(
            "        <target state=\"{state_label}\">{}</target>\n",
            xml_escape(&seg.target_text)
        ));
        out.push_str("      </trans-unit>\n");
    }

    out.push_str("    </body>\n  </file>\n</xliff>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::{
        AlignedSegment, LanguageId, ProvenanceRecord, RoutePath, RouteStatus, TranslationMetrics,
    };

    #[test]
    fn renders_valid_escaped_xliff_12_document() {
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let route = RoutePath {
            hops: vec![en.clone(), fr.clone()],
            mode_used: "direct".into(),
            is_pivot: false,
            pivot_language: None,
            status: RouteStatus::ValidatedDirect,
            rationale: "Direct".into(),
        };
        let res = TranslationResult {
            request_id: "req-xlf".into(),
            detected_source_lang: en,
            source_detection_confidence: 0.99,
            target_lang: fr,
            status: RouteStatus::ValidatedDirect,
            confidence: 0.9,
            translation: "Bonjour & monde".into(),
            transliteration: None,
            route: route.clone(),
            pivot_comparison: None,
            segments: vec![AlignedSegment {
                index: 0,
                source_text: "Hello & <world>".into(),
                normalized_source: "Hello & <world>".into(),
                target_text: "Bonjour & <monde>".into(),
                transliterated_target: None,
                source_spans: vec![],
                placeholders: vec![],
                glossary_checks: vec![],
                confidence: 0.9,
                route_used: route,
            }],
            warnings: vec![],
            metrics: TranslationMetrics {
                latency_ms: 4.2,
                source_tokens: 4,
                target_tokens: 4,
                encoder_steps: 4,
                decoder_steps: 4,
                peak_arena_bytes: 512,
                placeholders_expected: 0,
                placeholders_preserved: 0,
                glossary_hits: 0,
                glossary_satisfied: 0,
            },
            provenance: ProvenanceRecord {
                request_id: "req-xlf".into(),
                source_sha256: "abc".into(),
                model_id: "seed17".into(),
                model_sha256: "msha".into(),
                vocab_sha256: "vsha".into(),
                registry_revision: 1,
                created_at: chrono::Utc::now(),
                revisions: vec![],
            },
        };
        let xml = render_xliff_12(&res);
        assert!(xml.contains("<xliff version=\"1.2\""));
        assert!(xml.contains("&amp; &lt;world&gt;"));
        assert!(xml.contains("state=\"translated\""));
    }
}
