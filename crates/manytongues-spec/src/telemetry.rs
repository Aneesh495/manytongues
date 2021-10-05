//! Structured experiment run metadata and acceptance gate contracts (G01-G06).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GateStatus {
    Passed,
    OpenBounded,
    Failed,
    Blocked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateCheckResult {
    pub gate_id: String,
    pub title: String,
    pub status: GateStatus,
    pub summary: String,
    pub artifact_path: String,
    pub metrics: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeedTrainingSnapshot {
    pub model_id: String,
    pub seed: u64,
    pub steps: usize,
    pub final_train_loss: f64,
    pub dev_loss: f64,
    pub wall_seconds: f64,
    pub mtw_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExperimentRunRecord {
    pub run_id: String,
    pub source_revision: String,
    pub created_at: DateTime<Utc>,
    pub gates: Vec<GateCheckResult>,
    pub seeds: Vec<SeedTrainingSnapshot>,
}
