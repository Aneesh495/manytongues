//! Constrained beam search decoding with length normalization, repetition penalty,
//! placeholder token conservation, streaming deltas, and calibrated decoding stats.

use std::cmp::Ordering;
use std::collections::HashSet;

use manytongues_spec::RuntimeConfig;
use manytongues_vocab::UnigramVocab;
use serde::{Deserialize, Serialize};

use crate::tensor::softmax_inplace;
use crate::weights::{DecoderKvCache, ManyTonguesModel};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamDelta {
    pub step: usize,
    pub token_id: u32,
    pub text_so_far: String,
    pub finished: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecodeStats {
    pub steps: usize,
    pub mean_log_prob: f32,
    pub mean_top2_margin: f32,
    pub mean_entropy: f32,
    pub attention_coverage: f32,
}

#[derive(Debug, Clone)]
pub struct BeamOutput {
    pub token_ids: Vec<u32>,
    pub text: String,
    pub stats: DecodeStats,
}

#[derive(Clone)]
struct Hypothesis {
    tokens: Vec<u32>,
    raw_log_prob: f32,
    cache: DecoderKvCache,
    margins: Vec<f32>,
    entropies: Vec<f32>,
    max_attn_per_src: Vec<f32>,
    finished: bool,
}

impl Hypothesis {
    fn normalized_score(&self, length_penalty: f32) -> f32 {
        let len = self.tokens.len().max(1) as f32;
        let lp = ((5.0 + len) / 6.0).powf(length_penalty);
        self.raw_log_prob / lp
    }
}

/// Decodes target subword sequence via constrained beam search with optional streaming callback.
pub fn decode_beam<F>(
    model: &ManyTonguesModel,
    vocab: &UnigramVocab,
    source_ids: &[u32],
    initial_prefix: &[u32],
    required_placeholder_ids: &[u32],
    cfg: &RuntimeConfig,
    mut on_stream: Option<F>,
) -> BeamOutput
where
    F: FnMut(StreamDelta),
{
    let enc = model.encode(source_ids);
    let eos_id = vocab.special_ids.eos_id;
    let pad_id = vocab.special_ids.pad_id;

    let mut init_cache = model.new_kv_cache();
    let mut step_pos = 0usize;
    let start_ids = if initial_prefix.is_empty() {
        vec![vocab.special_ids.bos_id]
    } else {
        initial_prefix.to_vec()
    };

    for &tok in &start_ids[..start_ids.len().saturating_sub(1)] {
        let _ = model.decode_step(tok, step_pos, &enc, &mut init_cache);
        step_pos += 1;
    }

    let mut beams = vec![Hypothesis {
        tokens: start_ids,
        raw_log_prob: 0.0,
        cache: init_cache,
        margins: Vec::new(),
        entropies: Vec::new(),
        max_attn_per_src: vec![0.0f32; enc.seq_len],
        finished: false,
    }];

    let max_steps = cfg.max_decode_tokens.min((source_ids.len() * 3).max(24));
    let required_set: HashSet<u32> = required_placeholder_ids.iter().copied().collect();

    for step in 0..max_steps {
        let mut candidates: Vec<Hypothesis> = Vec::new();
        let all_done = beams.iter().all(|b| b.finished);
        if all_done {
            break;
        }

        for beam in beams {
            if beam.finished {
                candidates.push(beam);
                continue;
            }
            let last_tok = *beam.tokens.last().unwrap_or(&vocab.special_ids.bos_id);
            let mut next_cache = beam.cache.clone();
            let (mut logits, cross_attn) =
                model.decode_step(last_tok, step_pos + step, &enc, &mut next_cache);

            // Prevent PAD and UNK emission during constrained decoding
            if (pad_id as usize) < logits.len() {
                logits[pad_id as usize] = -1e9;
            }
            if (vocab.special_ids.unk_id as usize) < logits.len() {
                logits[vocab.special_ids.unk_id as usize] = -1e9;
            }

            // Repetition penalty + consecutive token & trigram blocking on emitted non-placeholder tokens
            let seen: HashSet<u32> = beam.tokens.iter().copied().collect();
            for &prev in &seen {
                if let Some(l) = logits.get_mut(prev as usize) {
                    if *l > 0.0 {
                        *l /= cfg.repetition_penalty;
                    } else {
                        *l *= cfg.repetition_penalty;
                    }
                }
            }
            if beam.tokens.len() >= 2 && beam.tokens[beam.tokens.len() - 1] == beam.tokens[beam.tokens.len() - 2] {
                let rep_tok = beam.tokens[beam.tokens.len() - 1];
                if rep_tok != eos_id && (rep_tok as usize) < logits.len() {
                    logits[rep_tok as usize] = -1e9;
                }
            }
            if beam.tokens.len() >= 3 {
                let tail2 = &beam.tokens[beam.tokens.len() - 2..];
                for win in beam.tokens.windows(3) {
                    if &win[0..2] == tail2 && win[2] != eos_id && (win[2] as usize) < logits.len() {
                        logits[win[2] as usize] = -1e9;
                    }
                }
            }

            // Constrained beam search:
            // 1) Disallow unrequested placeholder tokens and already-emitted placeholders (1:1 conservation)
            // 2) Prevent premature EOS while required placeholders remain
            let emitted: HashSet<u32> = beam.tokens.iter().copied().collect();
            for (idx, piece) in vocab.pieces.iter().enumerate() {
                if piece.piece.starts_with('⟦') {
                    let pid = idx as u32;
                    if !required_set.contains(&pid) || emitted.contains(&pid) {
                        logits[idx] = -1e9;
                    }
                }
            }
            let missing_placeholders: Vec<u32> = required_set
                .iter()
                .copied()
                .filter(|id| !emitted.contains(id))
                .collect();
            if cfg.enforce_placeholder_balance && !missing_placeholders.is_empty() {
                if (eos_id as usize) < logits.len() {
                    logits[eos_id as usize] = -1e9;
                }
                let remaining_steps = max_steps.saturating_sub(step);
                if remaining_steps <= missing_placeholders.len() + 1 {
                    for (idx, l) in logits.iter_mut().enumerate() {
                        if !missing_placeholders.contains(&(idx as u32)) {
                            *l = -1e9;
                        }
                    }
                } else {
                    for pid in &missing_placeholders {
                        if let Some(l) = logits.get_mut(*pid as usize) {
                            *l += 4.0;
                        }
                    }
                }
            }

            let mut probs = logits.clone();
            softmax_inplace(&mut probs);

            // Entropy & top2 margin for calibrated QE
            let mut sorted_probs: Vec<(usize, f32)> = probs.iter().copied().enumerate().collect();
            sorted_probs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(Ordering::Equal));
            let p1 = sorted_probs.first().map(|x| x.1).unwrap_or(0.0);
            let p2 = sorted_probs.get(1).map(|x| x.1).unwrap_or(0.0);
            let entropy: f32 = probs
                .iter()
                .filter(|&&p| p > 1e-7)
                .map(|&p| -p * p.ln())
                .sum();

            let mut updated_cov = beam.max_attn_per_src.clone();
            for (s_idx, &a) in cross_attn.iter().enumerate() {
                if s_idx < updated_cov.len() && a > updated_cov[s_idx] {
                    updated_cov[s_idx] = a;
                }
            }

            for &(tok_idx, prob) in sorted_probs.iter().take(cfg.beam_size) {
                let tok_id = tok_idx as u32;
                let lp = prob.max(1e-9).ln();
                let mut next_tokens = beam.tokens.clone();
                next_tokens.push(tok_id);
                let mut next_margins = beam.margins.clone();
                next_margins.push(p1 - p2);
                let mut next_ent = beam.entropies.clone();
                next_ent.push(entropy);

                candidates.push(Hypothesis {
                    tokens: next_tokens,
                    raw_log_prob: beam.raw_log_prob + lp,
                    cache: next_cache.clone(),
                    margins: next_margins,
                    entropies: next_ent,
                    max_attn_per_src: updated_cov.clone(),
                    finished: tok_id == eos_id,
                });
            }
        }

        candidates.sort_by(|a, b| {
            b.normalized_score(cfg.length_penalty)
                .partial_cmp(&a.normalized_score(cfg.length_penalty))
                .unwrap_or(Ordering::Equal)
        });
        candidates.truncate(cfg.beam_size);
        beams = candidates;

        if let Some(ref mut cb) = on_stream
            && let Some(best) = beams.first()
            && (step % cfg.limits.stream_chunk_tokens.max(1) == 0 || best.finished)
        {
            let text_so_far = vocab.decode(&best.tokens);
            cb(StreamDelta {
                step: step + 1,
                token_id: *best.tokens.last().unwrap_or(&eos_id),
                text_so_far,
                finished: best.finished,
            });
        }
    }

    let best = beams.into_iter().next().unwrap();
    let trimmed: Vec<u32> = best
        .tokens
        .into_iter()
        .skip(1) // drop initial BOS/lang prefix
        .take_while(|&t| t != eos_id)
        .collect();
    let n_steps = trimmed.len().max(1);
    let mean_margin = if best.margins.is_empty() {
        0.0
    } else {
        best.margins.iter().sum::<f32>() / best.margins.len() as f32
    };
    let mean_entropy = if best.entropies.is_empty() {
        0.0
    } else {
        best.entropies.iter().sum::<f32>() / best.entropies.len() as f32
    };
    let cov = if best.max_attn_per_src.is_empty() {
        0.0
    } else {
        best.max_attn_per_src.iter().sum::<f32>() / best.max_attn_per_src.len() as f32
    };

    let text = vocab.decode(&trimmed);
    BeamOutput {
        token_ids: trimmed,
        text,
        stats: DecodeStats {
            steps: n_steps,
            mean_log_prob: best.raw_log_prob / (n_steps as f32),
            mean_top2_margin: mean_margin,
            mean_entropy,
            attention_coverage: cov.clamp(0.0, 1.0),
        },
    }
}
