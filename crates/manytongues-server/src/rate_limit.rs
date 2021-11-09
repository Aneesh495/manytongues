//! Token-bucket concurrency limiter and request size guard protecting runtime bounds.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use manytongues_spec::{ErrorCode, ManyTonguesError, Result};

/// Bounded concurrent translation permit guard.
#[derive(Clone)]
pub struct ConcurrencyGuard {
    active: Arc<AtomicUsize>,
    max_concurrent: usize,
}

pub struct Permit {
    active: Arc<AtomicUsize>,
}

impl Drop for Permit {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::SeqCst);
    }
}

impl ConcurrencyGuard {
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            active: Arc::new(AtomicUsize::new(0)),
            max_concurrent: max_concurrent.max(1),
        }
    }

    pub fn try_acquire(&self) -> Result<Permit> {
        loop {
            let cur = self.active.load(Ordering::SeqCst);
            if cur >= self.max_concurrent {
                return Err(ManyTonguesError::new(
                    ErrorCode::ResourceExhausted,
                    format!("Server concurrency cap ({}) reached", self.max_concurrent),
                ));
            }
            if self
                .active
                .compare_exchange(cur, cur + 1, Ordering::SeqCst, Ordering::SeqCst)
                .is_ok()
            {
                return Ok(Permit {
                    active: self.active.clone(),
                });
            }
        }
    }

    pub fn in_flight(&self) -> usize {
        self.active.load(Ordering::SeqCst)
    }
}
