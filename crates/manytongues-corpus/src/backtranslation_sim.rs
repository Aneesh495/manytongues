//! Round-trip synthetic back-translation (BT) quality scoring combining character
//! 4-gram overlap, numeric preservation, length ratio bounds, and copy-through detection.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::io::ParallelRecord;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BtCycleScore {
    pub record_id: String,
    pub char4_f1: f64,
    pub length_ratio: f64,
    pub numbers_preserved: bool,
    pub is_copy_through: bool,
    pub accepted: bool,
    pub rejection_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BtCycleBatchSummary {
    pub total_candidates: usize,
    pub accepted_count: usize,
    pub rejected_count: usize,
    pub mean_cycle_f1: f64,
    pub verdicts: Vec<BtCycleScore>,
}

fn char_4grams(s: &str) -> HashSet<Vec<char>> {
    let chars: Vec<char> = s.to_lowercase().chars().filter(|c| !c.is_whitespace()).collect();
    if chars.len() < 4 {
        return if chars.is_empty() {
            HashSet::new()
        } else {
            HashSet::from([chars])
        };
    }
    chars.windows(4).map(|w| w.to_vec()).collect()
}

fn extract_ascii_digits_set(s: &str) -> HashSet<String> {
    let mut set = HashSet::new();
    let mut buf = String::new();
    for ch in s.chars() {
        if ch.is_ascii_digit() {
            buf.push(ch);
        } else if !buf.is_empty() {
            set.insert(std::mem::take(&mut buf));
        }
    }
    if !buf.is_empty() {
        set.insert(buf);
    }
    set
}

/// Evaluates whether a forward-translated / back-translated synthetic pair (`original_monolingual`
/// vs `roundtrip_reconstruction`) meets strict cycle consistency without script copy-through.
pub fn score_bt_roundtrip(
    record_id: &str,
    original_monolingual: &str,
    synthetic_intermediate: &str,
    roundtrip_reconstruction: &str,
    min_cycle_f1: f64,
) -> BtCycleScore {
    let orig_trimmed = original_monolingual.trim();
    let inter_trimmed = synthetic_intermediate.trim();
    let rt_trimmed = roundtrip_reconstruction.trim();

    let g_orig = char_4grams(orig_trimmed);
    let g_rt = char_4grams(rt_trimmed);
    let inter_sec = g_orig.intersection(&g_rt).count();
    let prec = inter_sec as f64 / g_rt.len().max(1) as f64;
    let rec = inter_sec as f64 / g_orig.len().max(1) as f64;
    let char4_f1 = if prec + rec > 0.0 {
        2.0 * prec * rec / (prec + rec)
    } else {
        0.0
    };

    let len_o = orig_trimmed.chars().count().max(1) as f64;
    let len_i = inter_trimmed.chars().count() as f64;
    let length_ratio = len_i / len_o;

    let nums_orig = extract_ascii_digits_set(orig_trimmed);
    let nums_inter = extract_ascii_digits_set(inter_trimmed);
    let numbers_preserved = nums_orig.is_subset(&nums_inter);

    let is_copy_through = !orig_trimmed.is_empty()
        && orig_trimmed.to_lowercase() == inter_trimmed.to_lowercase()
        && orig_trimmed.chars().count() > 16;

    let mut rejection_reason = None;
    if is_copy_through {
        rejection_reason = Some("trivial_copy_through".to_string());
    } else if !numbers_preserved {
        rejection_reason = Some("missing_numeric_tokens".to_string());
    } else if !(0.35..=2.85).contains(&length_ratio) {
        rejection_reason = Some(format!("extreme_length_ratio_{length_ratio:.2}"));
    } else if char4_f1 < min_cycle_f1 {
        rejection_reason = Some(format!("low_cycle_f1_{char4_f1:.3}"));
    }

    let accepted = rejection_reason.is_none();
    BtCycleScore {
        record_id: record_id.to_string(),
        char4_f1,
        length_ratio,
        numbers_preserved,
        is_copy_through,
        accepted,
        rejection_reason,
    }
}

/// Filters a batch of candidate back-translated `ParallelRecord` entries alongside their
/// reconstructed target cycles.
pub fn filter_bt_batch(
    candidates: &[(ParallelRecord, String)], // (record, roundtrip_target_reconstruction)
    min_cycle_f1: f64,
) -> (Vec<ParallelRecord>, BtCycleBatchSummary) {
    let mut kept = Vec::new();
    let mut verdicts = Vec::with_capacity(candidates.len());
    let mut sum_f1 = 0.0_f64;

    for (rec, rt) in candidates {
        let score = score_bt_roundtrip(
            &rec.id,
            &rec.target_text,
            &rec.source_text,
            rt,
            min_cycle_f1,
        );
        sum_f1 += score.char4_f1;
        if score.accepted {
            let mut accepted_rec = rec.clone();
            accepted_rec.is_back_translated = true;
            kept.push(accepted_rec);
        }
        verdicts.push(score);
    }

    let n = candidates.len();
    let accepted_count = kept.len();
    let summary = BtCycleBatchSummary {
        total_candidates: n,
        accepted_count,
        rejected_count: n.saturating_sub(accepted_count),
        mean_cycle_f1: sum_f1 / n.max(1) as f64,
        verdicts,
    };
    (kept, summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::{DomainHint, LanguageId};

    #[test]
    fn filters_low_cycle_and_numeric_corruption_in_back_translations() {
        let good = score_bt_roundtrip(
            "bt1",
            "NovaCore reduced latency by 34%.",
            "NovaCore a réduit la latence de 34%.",
            "NovaCore reduced latency by 34%.",
            0.55,
        );
        assert!(good.accepted);

        let copy = score_bt_roundtrip(
            "bt2",
            "This is a long untranslated English source sentence.",
            "This is a long untranslated English source sentence.",
            "This is a long untranslated English source sentence.",
            0.55,
        );
        assert!(!copy.accepted);
        assert_eq!(copy.rejection_reason.as_deref(), Some("trivial_copy_through"));

        let dropped_num = score_bt_roundtrip(
            "bt3",
            "Latency across 12 shards dropped",
            "La latence sur des partitions a baissé",
            "Latency across shards dropped",
            0.40,
        );
        assert!(!dropped_num.accepted);
        assert_eq!(dropped_num.rejection_reason.as_deref(), Some("missing_numeric_tokens"));

        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();
        let rec = ParallelRecord {
            id: "r1".to_string(),
            corpus_id: "bt".to_string(),
            license: "CC-BY-2.0-FR".to_string(),
            domain: DomainHint::General,
            source_lang: fr,
            target_lang: en,
            source_text: "Bonjour monde 10".to_string(),
            target_text: "Hello world 10".to_string(),
            doc_id: None,
            segment_index: 0,
            is_back_translated: false,
        };
        let (kept, batch_rep) = filter_bt_batch(&[(rec, "Hello world 10".to_string())], 0.50);
        assert_eq!(kept.len(), 1);
        assert_eq!(batch_rep.accepted_count, 1);
    }
}
