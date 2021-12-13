//! Curriculum ordering by length, script diversity, and domain balance for staged training.

use std::cmp::Ordering;

use manytongues_spec::ScriptCode;

use crate::io::ParallelRecord;

/// Assigns a deterministic difficulty score `[0..]` favoring shorter, single-script pairs early.
pub fn difficulty_score(rec: &ParallelRecord) -> f64 {
    let len_score = (rec.source_text.split_whitespace().count()
        + rec.target_text.split_whitespace().count()) as f64
        * 0.5;
    let script_penalty = if rec.source_lang.script() == rec.target_lang.script() {
        0.0
    } else if rec.source_lang.script() == ScriptCode::Arab
        || rec.target_lang.script() == ScriptCode::Arab
    {
        6.0
    } else {
        3.5
    };
    let bt_penalty = if rec.is_back_translated { 2.0 } else { 0.0 };
    len_score + script_penalty + bt_penalty
}

/// Orders parallel records from easiest curriculum stage to hardest while preserving tie determinism.
pub fn sort_by_curriculum(records: &mut [ParallelRecord]) {
    records.sort_by(|a, b| {
        difficulty_score(a)
            .partial_cmp(&difficulty_score(b))
            .unwrap_or(Ordering::Equal)
            .then_with(|| a.id.cmp(&b.id))
    });
}
