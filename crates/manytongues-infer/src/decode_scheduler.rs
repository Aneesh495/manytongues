//! Dynamic length-bucketed micro-batch scheduler keeping token padding overhead
//! minimal and bounding per-batch CPU memory footprints.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedSegment {
    pub segment_index: usize,
    pub approx_tokens: usize,
    pub estimated_cost_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledBatch {
    pub batch_id: usize,
    pub segment_indices: Vec<usize>,
    pub max_tokens_in_batch: usize,
    pub padded_total_tokens: usize,
    pub active_tokens: usize,
    pub padding_efficiency: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchedulePlan {
    pub batches: Vec<ScheduledBatch>,
    pub overall_padding_efficiency: f64,
}

/// Packs variable-length segments into length-sorted token-budgeted batches without losing
/// original `segment_index` identity for deterministic output reassembly.
pub fn schedule_token_batches(
    segments: &[String],
    max_tokens_per_batch: usize,
    max_segments_per_batch: usize,
) -> SchedulePlan {
    let token_cap = max_tokens_per_batch.max(32);
    let seg_cap = max_segments_per_batch.max(1);

    let mut items: Vec<(usize, usize)> = segments
        .iter()
        .enumerate()
        .map(|(i, s)| {
            // Conservative UTF-8 word+subword estimate
            let est = s.split_whitespace().count().saturating_mul(2).max(4);
            (i, est)
        })
        .collect();
    items.sort_by_key(|&(_, len)| len);

    let mut batches = Vec::new();
    let mut cur_indices = Vec::new();
    let mut cur_max = 0usize;
    let mut cur_active = 0usize;
    let mut total_padded = 0usize;
    let mut total_active = 0usize;

    for (orig_idx, tok_len) in items {
        let next_max = cur_max.max(tok_len);
        let next_count = cur_indices.len() + 1;
        let would_exceed_tokens = next_max * next_count > token_cap && !cur_indices.is_empty();
        let would_exceed_segs = next_count > seg_cap && !cur_indices.is_empty();

        if would_exceed_tokens || would_exceed_segs {
            let padded = cur_max * cur_indices.len();
            total_padded += padded;
            total_active += cur_active;
            batches.push(ScheduledBatch {
                batch_id: batches.len(),
                segment_indices: std::mem::take(&mut cur_indices),
                max_tokens_in_batch: cur_max,
                padded_total_tokens: padded,
                active_tokens: cur_active,
                padding_efficiency: cur_active as f64 / padded.max(1) as f64,
            });
            cur_max = 0;
            cur_active = 0;
        }

        cur_indices.push(orig_idx);
        cur_max = cur_max.max(tok_len);
        cur_active += tok_len;
    }

    if !cur_indices.is_empty() {
        let padded = cur_max * cur_indices.len();
        total_padded += padded;
        total_active += cur_active;
        batches.push(ScheduledBatch {
            batch_id: batches.len(),
            segment_indices: cur_indices,
            max_tokens_in_batch: cur_max,
            padded_total_tokens: padded,
            active_tokens: cur_active,
            padding_efficiency: cur_active as f64 / padded.max(1) as f64,
        });
    }

    SchedulePlan {
        batches,
        overall_padding_efficiency: total_active as f64 / total_padded.max(1) as f64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_bucketing_packs_batches_with_high_efficiency() {
        let inputs = vec![
            "Hi".to_string(),
            "Hello world this is medium length".to_string(),
            "Ok".to_string(),
            "Another short".to_string(),
            "A much longer technical release note detailing multi-shard latency".to_string(),
        ];
        let plan = schedule_token_batches(&inputs, 40, 3);
        assert!(plan.batches.len() >= 2);
        let covered: usize = plan.batches.iter().map(|b| b.segment_indices.len()).sum();
        assert_eq!(covered, inputs.len());
        assert!(plan.overall_padding_efficiency > 0.60);
    }
}
