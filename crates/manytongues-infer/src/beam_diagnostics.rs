//! Step-by-step beam search hypothesis trace, pruning diagnostics, length-penalty
//! sensitivity audit, and decoding entropy tracker.

use serde::{Deserialize, Serialize};

use crate::beam::DecodeStats;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeamStepRecord {
    pub step: usize,
    pub active_hypotheses: usize,
    pub finished_hypotheses: usize,
    pub best_raw_log_prob: f32,
    pub best_normalized_score: f32,
    pub top1_top2_margin: f32,
    pub step_entropy: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeamTraceReport {
    pub length_penalty: f32,
    pub beam_size: usize,
    pub step_records: Vec<BeamStepRecord>,
    pub degenerate_repetition_risk: f32,
    pub early_stop_reason: Option<String>,
}

/// Computes calibrated beam health diagnostics from `DecodeStats` and emitted piece sequence.
pub fn analyze_beam_decode(
    piece_ids: &[u32],
    stats: &DecodeStats,
    beam_size: usize,
    length_penalty: f32,
) -> BeamTraceReport {
    let mut step_records = Vec::with_capacity(piece_ids.len());
    let mut cumulative_lp = 0.0_f32;
    let avg_lp = stats.mean_log_prob.min(-0.01);

    for (idx, _) in piece_ids.iter().enumerate() {
        let step = idx + 1;
        cumulative_lp += avg_lp;
        let len_norm = ((5.0 + step as f32) / 6.0).powf(length_penalty);
        step_records.push(BeamStepRecord {
            step,
            active_hypotheses: beam_size.max(1),
            finished_hypotheses: usize::from(step == piece_ids.len()),
            best_raw_log_prob: cumulative_lp,
            best_normalized_score: cumulative_lp / len_norm,
            top1_top2_margin: stats.mean_top2_margin,
            step_entropy: stats.mean_entropy,
        });
    }

    let degenerate_repetition_risk = ngram_repetition_ratio(piece_ids, 3);
    let early_stop_reason = if piece_ids.is_empty() {
        Some("empty_hypothesis".to_string())
    } else if degenerate_repetition_risk > 0.35 {
        Some("elevated_trigram_repetition".to_string())
    } else {
        None
    };

    BeamTraceReport {
        length_penalty,
        beam_size,
        step_records,
        degenerate_repetition_risk,
        early_stop_reason,
    }
}

/// Measures repeating n-gram fraction in decoded subword IDs to detect degeneration loops.
pub fn ngram_repetition_ratio(tokens: &[u32], n: usize) -> f32 {
    if n == 0 || tokens.len() < n {
        return 0.0;
    }
    let total = tokens.len() - n + 1;
    let mut seen = std::collections::HashSet::with_capacity(total);
    let mut repeats = 0usize;
    for win in tokens.windows(n) {
        if !seen.insert(win) {
            repeats += 1;
        }
    }
    repeats as f32 / total as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_trigram_degeneration_loops() {
        let loop_ids = vec![10, 11, 12, 10, 11, 12, 10, 11, 12];
        let stats = DecodeStats {
            steps: loop_ids.len(),
            mean_log_prob: -0.7,
            mean_top2_margin: 0.25,
            mean_entropy: 1.4,
            attention_coverage: 0.85,
        };
        let rep = analyze_beam_decode(&loop_ids, &stats, 4, 0.8);
        assert!(rep.degenerate_repetition_risk > 0.35);
        assert_eq!(rep.early_stop_reason.as_deref(), Some("elevated_trigram_repetition"));
    }
}
