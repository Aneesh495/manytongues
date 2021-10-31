//! Bounded KV-cache memory arena and allocation budget tracker for concurrent decoding.

use manytongues_spec::{ErrorCode, ManyTonguesError, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArenaConfig {
    pub max_total_bytes: usize,
    pub max_seq_len: usize,
}

impl Default for ArenaConfig {
    fn default() -> Self {
        Self {
            max_total_bytes: 256 * 1024 * 1024, // 256 MiB KV cap
            max_seq_len: 512,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArenaStats {
    pub allocated_bytes: usize,
    pub peak_bytes: usize,
    pub active_sessions: usize,
    pub rejected_allocations: usize,
}

/// Deterministic KV-cache budget accountant preventing memory exhaustion under high beam concurrency.
#[derive(Debug, Clone)]
pub struct KvArenaTracker {
    cfg: ArenaConfig,
    allocated_bytes: usize,
    peak_bytes: usize,
    active_sessions: usize,
    rejected_allocations: usize,
}

impl KvArenaTracker {
    pub fn new(cfg: ArenaConfig) -> Self {
        Self {
            cfg,
            allocated_bytes: 0,
            peak_bytes: 0,
            active_sessions: 0,
            rejected_allocations: 0,
        }
    }

    /// Estimates KV bytes required for `beam_size` beams of `layers` x `seq_len` x `d_model` (K+V f32).
    pub fn estimate_request_bytes(
        layers: usize,
        seq_len: usize,
        d_model: usize,
        beam_size: usize,
    ) -> usize {
        layers * seq_len * d_model * 2 * 4 * beam_size.max(1)
    }

    pub fn reserve(&mut self, bytes: usize) -> Result<()> {
        if self.allocated_bytes + bytes > self.cfg.max_total_bytes {
            self.rejected_allocations += 1;
            return Err(ManyTonguesError::new(
                ErrorCode::ResourceExhausted,
                format!(
                    "KV arena budget exceeded ({} + {} > {})",
                    self.allocated_bytes, bytes, self.cfg.max_total_bytes
                ),
            ));
        }
        self.allocated_bytes += bytes;
        self.active_sessions += 1;
        if self.allocated_bytes > self.peak_bytes {
            self.peak_bytes = self.allocated_bytes;
        }
        Ok(())
    }

    pub fn release(&mut self, bytes: usize) {
        self.allocated_bytes = self.allocated_bytes.saturating_sub(bytes);
        self.active_sessions = self.active_sessions.saturating_sub(1);
    }

    pub fn stats(&self) -> ArenaStats {
        ArenaStats {
            allocated_bytes: self.allocated_bytes,
            peak_bytes: self.peak_bytes,
            active_sessions: self.active_sessions,
            rejected_allocations: self.rejected_allocations,
        }
    }
}
