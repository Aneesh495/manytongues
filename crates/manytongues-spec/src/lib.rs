//! Domain contracts, versioned language and script registries, configuration validation,
//! and typed error definitions for the ManyTongues translation runtime.

pub mod config;
pub mod contracts;
pub mod error;
pub mod policy;
pub mod registry;
pub mod telemetry;

pub use config::{
    RuntimeConfig, StorageLimits, TrainingConfig, CONFIG_SCHEMA_VERSION, DEFAULT_MAX_STORAGE_BYTES,
};
pub use contracts::{
    AlignedSegment, CapabilityCell, CapabilityMatrix, DomainHint, ExportFormat, GlossaryRule,
    GlossaryViolation, PlaceholderKind, PlaceholderRecord, ProvenanceRecord, RevisionEntry,
    RouteMode, RoutePath, RouteStatus, SegmentSpan, SpanKind, StyleHint, TranslationMetrics,
    TranslationRequest, TranslationResult,
};
pub use error::{ErrorCode, ManyTonguesError, Result};
pub use policy::{DeploymentMode, DeploymentPolicy, POLICY_SCHEMA_VERSION};
pub use registry::{
    LanguageDescriptor, LanguageId, LanguageRegistry, ResourceTrajectory, ScriptCode,
    ScriptDirection, ScriptProfile, TransliterationPolicy, REGISTRY_SCHEMA_VERSION,
};
pub use telemetry::{ExperimentRunRecord, GateCheckResult, GateStatus, SeedTrainingSnapshot};
