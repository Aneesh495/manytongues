//! Memory, disk storage, request size, and batch concurrency quota profiles
//! ensuring bounded footprint (`<= 5 GB` attributed local storage) across deployment profiles.

use serde::{Deserialize, Serialize};

use crate::error::{ErrorCode, ManyTonguesError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QuotaTier {
    EdgeEmbedded,
    WorkstationStandard,
    ServerHighThroughput,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceQuotaSpec {
    pub tier: QuotaTier,
    pub max_attributed_disk_bytes: u64,
    pub max_arena_bytes: usize,
    pub max_request_utf8_bytes: usize,
    pub max_segments_per_batch: usize,
    pub max_concurrent_workers: usize,
    pub max_beam_size: usize,
    pub max_decode_steps: usize,
}

impl ResourceQuotaSpec {
    pub fn for_tier(tier: QuotaTier) -> Self {
        match tier {
            QuotaTier::EdgeEmbedded => Self {
                tier,
                max_attributed_disk_bytes: 512 * 1024 * 1024,
                max_arena_bytes: 32 * 1024 * 1024,
                max_request_utf8_bytes: 16 * 1024,
                max_segments_per_batch: 64,
                max_concurrent_workers: 2,
                max_beam_size: 2,
                max_decode_steps: 96,
            },
            QuotaTier::WorkstationStandard => Self {
                tier,
                max_attributed_disk_bytes: 5_000_000_000,
                max_arena_bytes: 256 * 1024 * 1024,
                max_request_utf8_bytes: 128 * 1024,
                max_segments_per_batch: 500,
                max_concurrent_workers: 4,
                max_beam_size: 4,
                max_decode_steps: 192,
            },
            QuotaTier::ServerHighThroughput => Self {
                tier,
                max_attributed_disk_bytes: 5_000_000_000,
                max_arena_bytes: 512 * 1024 * 1024,
                max_request_utf8_bytes: 512 * 1024,
                max_segments_per_batch: 2_000,
                max_concurrent_workers: 8,
                max_beam_size: 6,
                max_decode_steps: 256,
            },
        }
    }

    /// Validates an incoming payload and runtime request parameters against this quota profile.
    pub fn check_request_limits(
        &self,
        utf8_bytes: usize,
        segment_count: usize,
        beam_size: usize,
    ) -> Result<()> {
        if utf8_bytes == 0 {
            return Err(ManyTonguesError::new(
                ErrorCode::EmptyInput,
                "Input text must not be empty",
            ));
        }
        if utf8_bytes > self.max_request_utf8_bytes {
            return Err(ManyTonguesError::new(
                ErrorCode::InputTooLarge,
                format!(
                    "Input payload {} bytes exceeds quota limit {} bytes for {:?}",
                    utf8_bytes, self.max_request_utf8_bytes, self.tier
                ),
            ));
        }
        if segment_count > self.max_segments_per_batch {
            return Err(ManyTonguesError::new(
                ErrorCode::ResourceExhausted,
                format!(
                    "Batch segment count {} exceeds limit {}",
                    segment_count, self.max_segments_per_batch
                ),
            ));
        }
        if beam_size > self.max_beam_size {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                format!(
                    "Beam size {} exceeds ceiling {} for {:?}",
                    beam_size, self.max_beam_size, self.tier
                ),
            ));
        }
        Ok(())
    }

    /// Checks total attributed local artifact bytes against the 5 GB storage ceiling.
    pub fn verify_storage_budget(&self, observed_disk_bytes: u64) -> Result<()> {
        if observed_disk_bytes > self.max_attributed_disk_bytes {
            return Err(ManyTonguesError::new(
                ErrorCode::ResourceExhausted,
                format!(
                    "Attributed disk usage {} bytes exceeds limit {} bytes",
                    observed_disk_bytes, self.max_attributed_disk_bytes
                ),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_storage_and_request_ceilings() {
        let q = ResourceQuotaSpec::for_tier(QuotaTier::WorkstationStandard);
        assert!(q.verify_storage_budget(1_200_000_000).is_ok());
        assert!(q.verify_storage_budget(6_000_000_000).is_err());
        assert!(q.check_request_limits(1024, 10, 4).is_ok());
        assert!(q.check_request_limits(0, 1, 1).is_err());
        assert!(q.check_request_limits(200_000, 1, 1).is_err());
    }
}
