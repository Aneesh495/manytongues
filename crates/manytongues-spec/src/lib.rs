//! Domain contracts, versioned language and script registries, configuration validation,
//! and typed error definitions for the ManyTongues translation runtime.

pub mod audit_policy;
pub mod benchmark_spec;
pub mod config;
pub mod contracts;
pub mod error;
pub mod lang_metadata;
pub mod matrix_schema;
pub mod policy;
pub mod quota;
pub mod registry;
pub mod telemetry;

pub use audit_policy::{AcceptancePolicySuite, GateAuditOutcome, GateRequirementSpec};
pub use benchmark_spec::{standard_benchmark_suite, BenchmarkProbeCase, BenchmarkSuiteSpec};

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
pub use lang_metadata::{
    typological_distance, typology_metadata, CanonicalWordOrder, LanguageFamily, TypologyMetadata,
};
pub use matrix_schema::{
    diff_capability_matrices, filter_matrix_cells, summarize_script_matrix_coverage,
    MatrixCellDelta, TrajectoryCoverageSummary,
};
pub use policy::{DeploymentMode, DeploymentPolicy, POLICY_SCHEMA_VERSION};
pub use quota::{QuotaTier, ResourceQuotaSpec};
pub use registry::{
    LanguageDescriptor, LanguageId, LanguageRegistry, ResourceTrajectory, ScriptCode,
    ScriptDirection, ScriptProfile, TransliterationPolicy, REGISTRY_SCHEMA_VERSION,
};
pub use telemetry::{ExperimentRunRecord, GateCheckResult, GateStatus, SeedTrainingSnapshot};
