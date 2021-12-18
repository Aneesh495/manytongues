//! Bounded parallel batch translation executor with cancellation check and segment progress.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use manytongues_spec::{ErrorCode, ManyTonguesError, Result, TranslationRequest, TranslationResult};

use crate::engine::TranslationEngine;

#[derive(Debug, Clone)]
pub struct BatchProgress {
    pub completed: usize,
    pub total: usize,
}

/// Executes a sequence of translation requests up to `max_segments` with cooperative cancellation.
pub fn execute_bounded_batch<F>(
    engine: &TranslationEngine,
    requests: &[TranslationRequest],
    cancel_flag: &Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<Vec<TranslationResult>>
where
    F: FnMut(BatchProgress),
{
    let max_segs = engine.config.runtime.limits.max_batch_segments;
    if requests.len() > max_segs {
        return Err(ManyTonguesError::new(
            ErrorCode::InputTooLarge,
            format!("Batch size {} exceeds max_batch_segments {max_segs}", requests.len()),
        ));
    }
    let mut results = Vec::with_capacity(requests.len());
    for (idx, req) in requests.iter().enumerate() {
        if cancel_flag.load(Ordering::SeqCst) {
            return Err(ManyTonguesError::new(
                ErrorCode::Cancelled,
                format!("Batch cancelled at segment {idx}"),
            ));
        }
        let res = engine.translate(req)?;
        results.push(res);
        on_progress(BatchProgress {
            completed: idx + 1,
            total: requests.len(),
        });
    }
    Ok(results)
}
