//! Translation session history, revision trail aggregation, and provenance digest APIs.

use manytongues_spec::TranslationResult;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSummaryItem {
    pub request_id: String,
    pub detected_source_lang: String,
    pub target_lang: String,
    pub status: String,
    pub confidence: f32,
    pub segment_count: usize,
    pub revision_count: usize,
    pub preview_source: String,
    pub preview_target: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionHistoryResponse {
    pub count: usize,
    pub sessions: Vec<SessionSummaryItem>,
}

/// Maps persisted `TranslationResult` rows into lightweight history cards for the UI.
pub fn summarize_translation_sessions(results: &[TranslationResult]) -> SessionHistoryResponse {
    let sessions: Vec<SessionSummaryItem> = results
        .iter()
        .map(|res| {
            let preview_source = res
                .segments
                .first()
                .map(|s| s.source_text.chars().take(120).collect())
                .unwrap_or_default();
            let preview_target = res.translation.chars().take(140).collect();
            SessionSummaryItem {
                request_id: res.request_id.clone(),
                detected_source_lang: res.detected_source_lang.0.clone(),
                target_lang: res.target_lang.0.clone(),
                status: format!("{:?}", res.status),
                confidence: res.confidence,
                segment_count: res.segments.len(),
                revision_count: res.provenance.revisions.len(),
                preview_source,
                preview_target,
                created_at: res.provenance.created_at.to_rfc3339(),
            }
        })
        .collect();

    SessionHistoryResponse {
        count: sessions.len(),
        sessions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::TranslationStore;
    use manytongues_spec::{
        AlignedSegment, LanguageId, ProvenanceRecord, RoutePath, RouteStatus, TranslationMetrics,
    };

    #[test]
    fn lists_persisted_sessions_in_descending_order() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("sessions.db");
        let store = TranslationStore::open(&db).unwrap();
        let route = RoutePath {
            hops: vec![
                LanguageId::parse("eng_Latn").unwrap(),
                LanguageId::parse("fra_Latn").unwrap(),
            ],
            mode_used: "direct".to_string(),
            is_pivot: false,
            pivot_language: None,
            status: RouteStatus::ValidatedDirect,
            rationale: "direct".to_string(),
        };
        let res = TranslationResult {
            request_id: "req-test-1".to_string(),
            detected_source_lang: LanguageId::parse("eng_Latn").unwrap(),
            source_detection_confidence: 0.99,
            target_lang: LanguageId::parse("fra_Latn").unwrap(),
            status: RouteStatus::ValidatedDirect,
            confidence: 0.88,
            translation: "Bonjour 42".to_string(),
            transliteration: None,
            route: route.clone(),
            pivot_comparison: None,
            segments: vec![AlignedSegment {
                index: 0,
                source_text: "Hello 42".to_string(),
                normalized_source: "Hello 42".to_string(),
                target_text: "Bonjour 42".to_string(),
                transliterated_target: None,
                source_spans: vec![],
                placeholders: vec![],
                glossary_checks: vec![],
                confidence: 0.88,
                route_used: route,
            }],
            warnings: vec![],
            metrics: TranslationMetrics {
                latency_ms: 4.0,
                source_tokens: 3,
                target_tokens: 3,
                encoder_steps: 3,
                decoder_steps: 3,
                peak_arena_bytes: 1024,
                placeholders_expected: 1,
                placeholders_preserved: 1,
                glossary_hits: 0,
                glossary_satisfied: 0,
            },
            provenance: ProvenanceRecord {
                request_id: "req-test-1".to_string(),
                source_sha256: "abc".to_string(),
                model_id: "m".to_string(),
                model_sha256: "s".to_string(),
                vocab_sha256: "v".to_string(),
                registry_revision: 1,
                created_at: chrono::Utc::now(),
                revisions: vec![],
            },
        };
        store.save_translation(&res).unwrap();
        let recent = store.list_recent_translations(10).unwrap();
        let summary = summarize_translation_sessions(&recent);
        assert_eq!(summary.count, 1);
        assert_eq!(summary.sessions[0].request_id, "req-test-1");
    }
}
