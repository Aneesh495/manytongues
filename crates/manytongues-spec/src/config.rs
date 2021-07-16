//! Versioned configuration schema and pre-mutation validation bounds.

use serde::{Deserialize, Serialize};

use crate::error::{ErrorCode, ManyTonguesError, Result};

/// Current supported configuration schema version.
pub const CONFIG_SCHEMA_VERSION: &str = "manytongues.config.v1";

/// Maximum attributed local project footprint in bytes (5,000,000,000 bytes).
pub const DEFAULT_MAX_STORAGE_BYTES: u64 = 5_000_000_000;

/// Storage, memory, and execution bounds enforced before launching pipelines.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StorageLimits {
    pub max_project_bytes: u64,
    pub max_input_chars: usize,
    pub max_batch_segments: usize,
    pub max_concurrent_workers: usize,
    pub stream_chunk_tokens: usize,
    pub request_timeout_ms: u64,
}

impl Default for StorageLimits {
    fn default() -> Self {
        Self {
            max_project_bytes: DEFAULT_MAX_STORAGE_BYTES,
            max_input_chars: 32_768,
            max_batch_segments: 4_096,
            max_concurrent_workers: 4,
            stream_chunk_tokens: 4,
            request_timeout_ms: 30_000,
        }
    }
}

/// Inference and routing runtime configuration.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RuntimeConfig {
    pub schema_version: String,
    pub offline_only: bool,
    pub beam_size: usize,
    pub max_decode_tokens: usize,
    pub length_penalty: f32,
    pub repetition_penalty: f32,
    pub pivot_hop_decay: f32,
    pub min_direct_confidence: f32,
    pub min_preview_confidence: f32,
    pub enforce_placeholder_balance: bool,
    pub enforce_glossary_constraints: bool,
    pub allow_unvalidated_preview: bool,
    pub limits: StorageLimits,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION.to_string(),
            offline_only: true,
            beam_size: 4,
            max_decode_tokens: 256,
            length_penalty: 0.7,
            repetition_penalty: 1.15,
            pivot_hop_decay: 0.86,
            min_direct_confidence: 0.52,
            min_preview_confidence: 0.25,
            enforce_placeholder_balance: true,
            enforce_glossary_constraints: true,
            allow_unvalidated_preview: true,
            limits: StorageLimits::default(),
        }
    }
}

impl RuntimeConfig {
    /// Validates every configuration invariant before any pipeline mutates state.
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != CONFIG_SCHEMA_VERSION {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidSchemaVersion,
                format!(
                    "Unsupported config schema version '{}'; expected '{}'",
                    self.schema_version, CONFIG_SCHEMA_VERSION
                ),
            )
            .with_field("schema_version")
            .with_remediation("Update config schema_version to manytongues.config.v1"));
        }
        if self.beam_size == 0 || self.beam_size > 16 {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                format!("beam_size {} must be between 1 and 16", self.beam_size),
            )
            .with_field("beam_size"));
        }
        if self.max_decode_tokens == 0 || self.max_decode_tokens > 2048 {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                format!(
                    "max_decode_tokens {} must be between 1 and 2048",
                    self.max_decode_tokens
                ),
            )
            .with_field("max_decode_tokens"));
        }
        if !(0.0..=3.0).contains(&self.length_penalty) {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                format!("length_penalty {} out of range [0.0, 3.0]", self.length_penalty),
            )
            .with_field("length_penalty"));
        }
        if !(1.0..=2.5).contains(&self.repetition_penalty) {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                format!(
                    "repetition_penalty {} out of range [1.0, 2.5]",
                    self.repetition_penalty
                ),
            )
            .with_field("repetition_penalty"));
        }
        if !(0.1..=1.0).contains(&self.pivot_hop_decay) {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                format!("pivot_hop_decay {} out of range [0.1, 1.0]", self.pivot_hop_decay),
            )
            .with_field("pivot_hop_decay"));
        }
        if !(0.0..=1.0).contains(&self.min_direct_confidence)
            || !(0.0..=1.0).contains(&self.min_preview_confidence)
            || self.min_preview_confidence > self.min_direct_confidence
        {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                "confidence thresholds must satisfy 0.0 <= min_preview_confidence <= min_direct_confidence <= 1.0",
            )
            .with_field("min_direct_confidence"));
        }
        if self.limits.max_project_bytes == 0
            || self.limits.max_project_bytes > DEFAULT_MAX_STORAGE_BYTES
        {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                format!(
                    "max_project_bytes {} must be in (0, {}]",
                    self.limits.max_project_bytes, DEFAULT_MAX_STORAGE_BYTES
                ),
            )
            .with_field("limits.max_project_bytes"));
        }
        if self.limits.max_input_chars == 0 || self.limits.max_concurrent_workers == 0 {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                "max_input_chars and max_concurrent_workers must be positive",
            )
            .with_field("limits"));
        }
        Ok(())
    }
}

/// Model training and data partitioning configuration contract.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TrainingConfig {
    pub schema_version: String,
    pub seed: u64,
    pub d_model: usize,
    pub n_heads: usize,
    pub n_encoder_layers: usize,
    pub n_decoder_layers: usize,
    pub d_ff: usize,
    pub dropout: f32,
    pub vocab_size: usize,
    pub sampling_temperature_start: f32,
    pub sampling_temperature_end: f32,
    pub label_smoothing: f32,
    pub learning_rate: f32,
    pub warmup_steps: usize,
    pub total_steps: usize,
    pub batch_size: usize,
}

impl Default for TrainingConfig {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION.to_string(),
            seed: 17,
            d_model: 256,
            n_heads: 8,
            n_encoder_layers: 4,
            n_decoder_layers: 4,
            d_ff: 1024,
            dropout: 0.1,
            vocab_size: 16_384,
            sampling_temperature_start: 1.0,
            sampling_temperature_end: 2.5,
            label_smoothing: 0.1,
            learning_rate: 5e-4,
            warmup_steps: 400,
            total_steps: 12_000,
            batch_size: 64,
        }
    }
}

impl TrainingConfig {
    /// Validates model geometry and optimizer hyperparameters before training starts.
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != CONFIG_SCHEMA_VERSION {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidSchemaVersion,
                format!("Unsupported training schema version '{}'", self.schema_version),
            )
            .with_field("schema_version"));
        }
        if self.d_model == 0 || self.n_heads == 0 || !self.d_model.is_multiple_of(self.n_heads) {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                "d_model must be positive and divisible by n_heads",
            )
            .with_field("d_model"));
        }
        if self.n_encoder_layers == 0 || self.n_decoder_layers == 0 {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                "encoder and decoder layer counts must be >= 1",
            )
            .with_field("n_encoder_layers"));
        }
        if self.vocab_size < 512 {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                "vocab_size must be at least 512 to accommodate byte fallback and controls",
            )
            .with_field("vocab_size"));
        }
        if self.sampling_temperature_start <= 0.0 || self.sampling_temperature_end <= 0.0 {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                "sampling temperatures must be strictly positive",
            )
            .with_field("sampling_temperature_start"));
        }
        if self.total_steps == 0 || self.batch_size == 0 || self.learning_rate <= 0.0 {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                "total_steps, batch_size, and learning_rate must be positive",
            )
            .with_field("total_steps"));
        }
        Ok(())
    }
}
