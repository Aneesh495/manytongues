//! Unified translation engine wiring Unicode preprocessing, language detection,
//! direct/pivot routing, glossary enforcement, carryover, beam decoding, and provenance.

use std::time::Instant;

use chrono::Utc;
use manytongues_routing::{
    apply_glossary_constraints, detect_language, prepare_glossary_substitutions, CarryoverWindow,
    RoutingGraph,
};
use manytongues_spec::{
    AlignedSegment, ErrorCode, LanguageId, LanguageRegistry, ManyTonguesError, ProvenanceRecord,
    Result, RouteMode, RoutePath, RouteStatus, RuntimeConfig, TranslationMetrics,
    TranslationRequest, TranslationResult, TransliterationPolicy,
};
use manytongues_unicode::{
    apply_transliteration_policy, extract_placeholders, normalize_for_script,
    rehydrate_placeholders, segment_code_switch, split_sentences,
};
use manytongues_vocab::UnigramVocab;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::beam::{decode_beam, StreamDelta};
use crate::retrieval::TranslationMemory;
use crate::weights::ManyTonguesModel;

#[derive(Debug, Clone)]
pub struct TranslationEngineConfig {
    pub runtime: RuntimeConfig,
    pub vocab_sha256: String,
}

/// Complete offline-capable runtime engine combining model, vocab, registry, routing, and TM.
pub struct TranslationEngine {
    pub config: TranslationEngineConfig,
    pub registry: LanguageRegistry,
    pub graph: RoutingGraph,
    pub vocab: UnigramVocab,
    pub model: ManyTonguesModel,
    pub tm: TranslationMemory,
}

impl TranslationEngine {
    pub fn new(
        runtime: RuntimeConfig,
        registry: LanguageRegistry,
        graph: RoutingGraph,
        vocab: UnigramVocab,
        vocab_sha256: String,
        model: ManyTonguesModel,
    ) -> Result<Self> {
        runtime.validate()?;
        Ok(Self {
            config: TranslationEngineConfig {
                runtime,
                vocab_sha256,
            },
            registry,
            graph,
            vocab,
            model,
            tm: TranslationMemory::default(),
        })
    }

    /// Translates a full document or single segment, optionally comparing direct vs pivot paths.
    pub fn translate(&self, req: &TranslationRequest) -> Result<TranslationResult> {
        self.translate_with_stream(req, None::<fn(StreamDelta)>)
    }

    /// Translates with optional streaming delta callbacks.
    pub fn translate_with_stream<F>(
        &self,
        req: &TranslationRequest,
        mut stream_cb: Option<F>,
    ) -> Result<TranslationResult>
    where
        F: FnMut(StreamDelta),
    {
        let start = Instant::now();
        let trimmed = req.text.trim();
        if trimmed.is_empty() {
            return Err(ManyTonguesError::new(
                ErrorCode::EmptyInput,
                "Input text must not be empty",
            ));
        }
        if trimmed.chars().count() > self.config.runtime.limits.max_input_chars {
            return Err(ManyTonguesError::new(
                ErrorCode::InputTooLarge,
                format!(
                    "Input exceeds max_input_chars ({})",
                    self.config.runtime.limits.max_input_chars
                ),
            ));
        }

        let target_desc = self.registry.resolve(&req.target_lang)?.clone();
        let detection = detect_language(trimmed, &self.registry);
        let src_desc = if let Some(ref explicit) = req.source_lang {
            self.registry.resolve(explicit)?.clone()
        } else {
            self.registry.resolve(detection.detected_language.as_str())?.clone()
        };
        let detect_conf = if req.source_lang.is_some() {
            1.0
        } else {
            detection.confidence
        };

        let decision = self.graph.plan_route(
            &src_desc.id,
            &target_desc.id,
            req.route_mode,
            &self.registry,
            &self.config.runtime,
        )?;

        let primary_res = self.execute_route(
            req,
            &src_desc.id,
            detect_conf,
            &target_desc.id,
            &decision.primary,
            decision.estimated_confidence_cap,
            start,
            stream_cb.as_mut(),
        )?;

        let mut final_res = primary_res;
        if req.route_mode == RouteMode::CompareDirectAndPivot
            && let Some(ref pivot_route) = decision.pivot_alternative
        {
            let pivot_res = self.execute_route(
                req,
                &src_desc.id,
                detect_conf,
                &target_desc.id,
                pivot_route,
                pivot_route.status.confidence_ceiling(),
                start,
                None::<&mut fn(StreamDelta)>,
            )?;
            final_res.pivot_comparison = Some(Box::new(pivot_res));
        }

        Ok(final_res)
    }

    #[allow(clippy::too_many_arguments)]
    fn execute_route<F>(
        &self,
        req: &TranslationRequest,
        src_lang: &LanguageId,
        detect_conf: f32,
        tgt_lang: &LanguageId,
        route: &RoutePath,
        confidence_cap: f32,
        start_time: Instant,
        mut stream_cb: Option<&mut F>,
    ) -> Result<TranslationResult>
    where
        F: FnMut(StreamDelta),
    {
        let sentences = split_sentences(req.text.trim());
        let mut carryover = CarryoverWindow::new(3, 400);
        for (i, ctx) in req.carryover_context.iter().enumerate() {
            carryover.push_segment(i, ctx.clone(), String::new());
        }

        let mut aligned_segments = Vec::with_capacity(sentences.len());
        let mut warnings = Vec::new();
        let mut total_src_tokens = 0usize;
        let mut total_tgt_tokens = 0usize;
        let mut total_enc_steps = 0usize;
        let mut total_dec_steps = 0usize;
        let mut expected_placeholders = 0usize;
        let mut preserved_placeholders = 0usize;
        let mut glossary_hits = 0usize;
        let mut glossary_satisfied = 0usize;
        let mut seg_confidences = Vec::new();

        let translit_policy = req.transliteration_policy.unwrap_or_else(|| {
            self.registry
                .resolve(tgt_lang.as_str())
                .map(|d| d.transliteration_default)
                .unwrap_or(TransliterationPolicy::FallbackOnly)
        });
        let target_supported = self
            .registry
            .resolve(tgt_lang.as_str())
            .map(|d| d.enabled_for_inference && d.script.is_launch_supported())
            .unwrap_or(false);

        for (seg_idx, raw_sent) in sentences.iter().enumerate() {
            let norm_src = normalize_for_script(raw_sent, src_lang.script());
            let spans = segment_code_switch(&norm_src, src_lang.script(), &req.protected_brands);

            // Prepare glossary slots first, then extract numeric/brand/URL placeholders
            let glossary_plan =
                prepare_glossary_substitutions(&norm_src, src_lang, tgt_lang, &req.glossary);
            let mut extracted = extract_placeholders(
                &glossary_plan.annotated_source,
                src_lang.script(),
                &req.protected_brands,
            );
            expected_placeholders += extracted.map.records.len();
            glossary_hits += glossary_plan.active_rules.len();

            // Run hops along chosen route
            let mut hop_text = extracted.masked_text.clone();
            let mut hop_confidence_acc = 1.0f32;
            let hops = if route.hops.len() >= 2 {
                route.hops.clone()
            } else {
                vec![src_lang.clone(), tgt_lang.clone()]
            };

            for win in hops.windows(2) {
                let h_src = &win[0];
                let h_tgt = &win[1];
                if h_src == h_tgt {
                    continue;
                }
                let src_ids = self.vocab.encode_conditioned(
                    &hop_text,
                    h_src,
                    h_tgt,
                    req.style,
                    req.domain,
                    &req.protected_brands,
                );
                total_src_tokens += src_ids.len();
                total_enc_steps += src_ids.len();

                let mut required_slots = Vec::new();
                for rec in &extracted.map.records {
                    if let Some(id) = self.vocab.token_to_id(&rec.token) {
                        required_slots.push(id);
                    }
                }
                for (slot, _) in &glossary_plan.slot_bindings {
                    if let Some(id) = self.vocab.token_to_id(slot) {
                        required_slots.push(id);
                    }
                }

                let tgt_lang_tok = format!("<lang:{h_tgt}>");
                let prefix = if let Some(tid) = self.vocab.token_to_id(&tgt_lang_tok) {
                    vec![self.vocab.special_ids.bos_id, tid]
                } else {
                    vec![self.vocab.special_ids.bos_id]
                };

                let beam_out = if let Some(cb) = stream_cb.as_deref_mut() {
                    decode_beam(
                        &self.model,
                        &self.vocab,
                        &src_ids,
                        &prefix,
                        &required_slots,
                        &self.config.runtime,
                        Some(cb),
                    )
                } else {
                    decode_beam(
                        &self.model,
                        &self.vocab,
                        &src_ids,
                        &prefix,
                        &required_slots,
                        &self.config.runtime,
                        None::<fn(StreamDelta)>,
                    )
                };

                total_tgt_tokens += beam_out.token_ids.len();
                total_dec_steps += beam_out.stats.steps;

                // Blend neural decode confidence with fuzzy TM anchor when trained model is active
                let mut candidate_text = beam_out.text;
                if let Some(tm_match) = self.tm.query(h_src, h_tgt, &hop_text)
                    && tm_match.similarity > 0.78
                    && (candidate_text.trim().is_empty() || self.model.header.trained_steps == 0)
                {
                    candidate_text = tm_match.target_text;
                }

                let step_conf = compute_step_confidence(
                    beam_out.stats.mean_top2_margin,
                    beam_out.stats.attention_coverage,
                    beam_out.stats.mean_entropy,
                );
                hop_confidence_acc *= step_conf;
                hop_text = candidate_text;
            }

            // Rehydrate reversible placeholders and glossary constraints
            let (with_placeholders, ph_report) =
                rehydrate_placeholders(&hop_text, &mut extracted.map);
            preserved_placeholders += ph_report.preserved_count;
            if !ph_report.all_preserved {
                warnings.push(format!(
                    "Segment {seg_idx}: missing/duplicated placeholders ({:?})",
                    ph_report.missing_tokens
                ));
            }

            let (with_glossary, g_checks) = apply_glossary_constraints(
                &with_placeholders,
                &glossary_plan,
                self.config.runtime.enforce_glossary_constraints,
            );
            glossary_satisfied += g_checks.iter().filter(|g| g.observed_in_target).count();

            let (final_seg_target, translit_sidecar) = apply_transliteration_policy(
                &with_glossary,
                tgt_lang.script(),
                translit_policy,
                target_supported,
            );

            let seg_conf = (hop_confidence_acc * detect_conf).min(confidence_cap);
            seg_confidences.push(seg_conf);
            carryover.push_segment(seg_idx, norm_src.clone(), final_seg_target.clone());

            aligned_segments.push(AlignedSegment {
                index: seg_idx,
                source_text: raw_sent.clone(),
                normalized_source: norm_src,
                target_text: final_seg_target,
                transliterated_target: translit_sidecar,
                source_spans: spans,
                placeholders: extracted.map.records,
                glossary_checks: g_checks,
                confidence: seg_conf,
                route_used: route.clone(),
            });
        }

        let combined_translation = aligned_segments
            .iter()
            .map(|s| s.target_text.as_str())
            .collect::<Vec<_>>()
            .join(" ");

        let combined_translit = {
            let parts: Vec<&str> = aligned_segments
                .iter()
                .filter_map(|s| s.transliterated_target.as_deref())
                .collect();
            if parts.is_empty() {
                None
            } else {
                Some(parts.join(" "))
            }
        };

        let overall_conf = if seg_confidences.is_empty() {
            0.0
        } else {
            (seg_confidences.iter().sum::<f32>() / seg_confidences.len() as f32).min(confidence_cap)
        };

        let final_status = if overall_conf < self.config.runtime.min_preview_confidence
            && !route.status.is_validated()
        {
            RouteStatus::AbstainedLowConfidence
        } else {
            route.status
        };

        let req_id = Uuid::new_v4().to_string();
        let src_sha = hex::encode(Sha256::digest(req.text.as_bytes()));
        let latency_ms = start_time.elapsed().as_secs_f64() * 1000.0;

        Ok(TranslationResult {
            request_id: req_id.clone(),
            detected_source_lang: src_lang.clone(),
            source_detection_confidence: detect_conf,
            target_lang: tgt_lang.clone(),
            status: final_status,
            confidence: overall_conf,
            translation: combined_translation,
            transliteration: combined_translit,
            route: route.clone(),
            pivot_comparison: None,
            segments: aligned_segments,
            warnings,
            metrics: TranslationMetrics {
                latency_ms,
                source_tokens: total_src_tokens,
                target_tokens: total_tgt_tokens,
                encoder_steps: total_enc_steps,
                decoder_steps: total_dec_steps,
                peak_arena_bytes: self.model.shared_embed.len() * 4,
                placeholders_expected: expected_placeholders,
                placeholders_preserved: preserved_placeholders,
                glossary_hits,
                glossary_satisfied,
            },
            provenance: ProvenanceRecord {
                request_id: req_id,
                source_sha256: src_sha,
                model_id: self.model.header.model_id.clone(),
                model_sha256: self.model.model_sha256.clone(),
                vocab_sha256: self.config.vocab_sha256.clone(),
                registry_revision: self.registry.registry_revision,
                created_at: Utc::now(),
                revisions: Vec::new(),
            },
        })
    }
}

fn compute_step_confidence(margin: f32, coverage: f32, entropy: f32) -> f32 {
    let norm_ent = (1.0 - (entropy / 8.0)).clamp(0.0, 1.0);
    (0.45 * margin.clamp(0.0, 1.0) + 0.30 * coverage.clamp(0.0, 1.0) + 0.25 * norm_ent)
        .clamp(0.10, 0.99)
}
