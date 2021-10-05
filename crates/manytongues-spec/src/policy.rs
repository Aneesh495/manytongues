//! Deployment safety policies, offline constraints, and per-script guardrails.

use serde::{Deserialize, Serialize};

use crate::error::{ErrorCode, ManyTonguesError, Result};
use crate::registry::ScriptCode;

pub const POLICY_SCHEMA_VERSION: &str = "manytongues.policy.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeploymentMode {
    StrictOffline,
    BalancedPreview,
    ResearchComparison,
}

/// Versioned runtime policy governing safety thresholds and fallback behaviors.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeploymentPolicy {
    pub schema_version: String,
    pub mode: DeploymentMode,
    pub allow_remote_fallback: bool,
    pub fail_on_placeholder_drop: bool,
    pub fail_on_glossary_miss: bool,
    pub max_pivot_hops: usize,
    pub unseen_script_confidence_cap: f32,
}

impl Default for DeploymentPolicy {
    fn default() -> Self {
        Self {
            schema_version: POLICY_SCHEMA_VERSION.to_string(),
            mode: DeploymentMode::StrictOffline,
            allow_remote_fallback: false,
            fail_on_placeholder_drop: true,
            fail_on_glossary_miss: false,
            max_pivot_hops: 2,
            unseen_script_confidence_cap: 0.45,
        }
    }
}

impl DeploymentPolicy {
    /// Validates policy bounds before applying to any runtime instance.
    pub fn validate(&self) -> Result<()> {
        if self.schema_version != POLICY_SCHEMA_VERSION {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidSchemaVersion,
                format!("Unsupported policy schema '{}'", self.schema_version),
            ));
        }
        if self.mode == DeploymentMode::StrictOffline && self.allow_remote_fallback {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                "StrictOffline deployment mode forbids remote fallback",
            ));
        }
        if self.max_pivot_hops == 0 || self.max_pivot_hops > 3 {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                "max_pivot_hops must be in 1..=3",
            ));
        }
        if !(0.0..=0.5).contains(&self.unseen_script_confidence_cap) {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                "unseen_script_confidence_cap must not exceed 0.50",
            ));
        }
        Ok(())
    }

    /// Returns whether a script is cleared for high-confidence production output under this policy.
    pub fn permits_high_confidence(&self, script: ScriptCode) -> bool {
        script.is_launch_supported()
    }
}
