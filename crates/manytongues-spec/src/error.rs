//! Typed error taxonomy for CLI, HTTP server, and verification outputs.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Stable machine-readable error codes emitted across CLI, REST API, and evidence artifacts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    InvalidSchemaVersion,
    InvalidConfig,
    InvalidLanguageId,
    UnsupportedScript,
    UnsupportedLanguagePair,
    ConfidenceGateRejected,
    InputTooLarge,
    EmptyInput,
    PlaceholderIntegrityFailure,
    GlossaryConstraintConflict,
    InvalidGlossaryEntry,
    ArtifactChecksumMismatch,
    ModelLoadFailure,
    VocabLoadFailure,
    CorpusLicenseRejected,
    CorpusLeakageDetected,
    NegativeControlFailure,
    IoFailure,
    Cancelled,
    ResourceExhausted,
    BatchJobNotFound,
    BatchJobInvalidTransition,
}

impl ErrorCode {
    /// Returns the HTTP status code appropriate for this domain error.
    pub fn http_status(self) -> u16 {
        match self {
            Self::InvalidSchemaVersion
            | Self::InvalidConfig
            | Self::InvalidLanguageId
            | Self::EmptyInput
            | Self::InvalidGlossaryEntry
            | Self::GlossaryConstraintConflict => 400,
            Self::InputTooLarge => 413,
            Self::UnsupportedScript | Self::UnsupportedLanguagePair | Self::ConfidenceGateRejected => {
                422
            }
            Self::BatchJobNotFound => 404,
            Self::BatchJobInvalidTransition => 409,
            Self::Cancelled => 499,
            Self::ResourceExhausted => 507,
            Self::PlaceholderIntegrityFailure
            | Self::ArtifactChecksumMismatch
            | Self::ModelLoadFailure
            | Self::VocabLoadFailure
            | Self::CorpusLicenseRejected
            | Self::CorpusLeakageDetected
            | Self::NegativeControlFailure
            | Self::IoFailure => 500,
        }
    }

    /// Indicates whether a client may safely retry the operation without changing inputs.
    pub fn is_retryable(self) -> bool {
        matches!(self, Self::IoFailure | Self::Cancelled | Self::ResourceExhausted)
    }
}

/// Primary structured error type returned by ManyTongues subsystems.
#[derive(Debug, Error, Clone, Serialize, Deserialize)]
#[error("{code:?}: {message}")]
pub struct ManyTonguesError {
    pub code: ErrorCode,
    pub message: String,
    pub field: Option<String>,
    pub remediation: Option<String>,
}

impl ManyTonguesError {
    /// Creates a new domain error with a stable code and human-readable explanation.
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            field: None,
            remediation: None,
        }
    }

    /// Attaches the offending configuration or request field name.
    pub fn with_field(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }

    /// Attaches actionable remediation guidance for operators or UI clients.
    pub fn with_remediation(mut self, remediation: impl Into<String>) -> Self {
        self.remediation = Some(remediation.into());
        self
    }
}

pub type Result<T> = std::result::Result<T, ManyTonguesError>;
