//! Request, response, routing status, glossary, alignment, and provenance contracts.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::registry::{LanguageId, ScriptCode, TransliterationPolicy};

/// Stylistic tone hint conditioned via decoder control tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum StyleHint {
    #[default]
    Neutral,
    Formal,
    Informal,
    Technical,
    Concise,
}

impl StyleHint {
    pub fn control_token(self) -> &'static str {
        match self {
            Self::Neutral => "<style:neutral>",
            Self::Formal => "<style:formal>",
            Self::Informal => "<style:informal>",
            Self::Technical => "<style:technical>",
            Self::Concise => "<style:concise>",
        }
    }
}

/// Domain hint used for domain mixing and terminology disambiguation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DomainHint {
    #[default]
    General,
    Conversational,
    Encyclopedic,
    Technical,
    ProductNote,
    LegalCompliance,
}

impl DomainHint {
    pub fn control_token(self) -> &'static str {
        match self {
            Self::General => "<domain:general>",
            Self::Conversational => "<domain:conversational>",
            Self::Encyclopedic => "<domain:encyclopedic>",
            Self::Technical => "<domain:technical>",
            Self::ProductNote => "<domain:product_note>",
            Self::LegalCompliance => "<domain:legal>",
        }
    }
}

/// Caller-requested routing mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RouteMode {
    #[default]
    Auto,
    DirectOnly,
    PivotOnly,
    CompareDirectAndPivot,
}

/// Explicit route validation outcome returned in every translation result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RouteStatus {
    ValidatedDirect,
    ValidatedPivot,
    PivotDegraded,
    UnvalidatedPreview,
    Unsupported,
    AbstainedLowConfidence,
}

impl RouteStatus {
    /// Returns true if the output is considered production-validated rather than degraded/preview.
    pub fn is_validated(self) -> bool {
        matches!(self, Self::ValidatedDirect | Self::ValidatedPivot)
    }

    /// Maximum allowable confidence score for each route status so unsafe pairs never emit high confidence.
    pub fn confidence_ceiling(self) -> f32 {
        match self {
            Self::ValidatedDirect => 1.0,
            Self::ValidatedPivot => 0.90,
            Self::PivotDegraded => 0.72,
            Self::UnvalidatedPreview => 0.45,
            Self::AbstainedLowConfidence => 0.25,
            Self::Unsupported => 0.0,
        }
    }
}

/// Concrete hop path chosen by the router.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutePath {
    pub hops: Vec<LanguageId>,
    pub mode_used: String,
    pub is_pivot: bool,
    pub pivot_language: Option<LanguageId>,
    pub status: RouteStatus,
    pub rationale: String,
}

/// Classification of spans segmented by the Unicode & code-switch front end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SpanKind {
    NativeText,
    CodeSwitchForeign,
    NumericQuantity,
    CurrencyUnit,
    ProtectedBrand,
    UrlOrEmail,
    CodeIdentifier,
    Placeholder,
    Punctuation,
}

/// A reversible slice of source text carrying byte offsets and detected script/language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SegmentSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub text: String,
    pub kind: SpanKind,
    pub script: ScriptCode,
    pub language_hint: Option<LanguageId>,
    pub placeholder_id: Option<String>,
}

/// Category of protected reversible placeholder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceholderKind {
    Number,
    QuantityUnit,
    BrandName,
    Url,
    Email,
    CodeToken,
    GlossaryTerm,
}

/// Mapping between an injected reversible token (e.g. `⟦NUM:0⟧`) and original surface string.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaceholderRecord {
    pub token: String,
    pub kind: PlaceholderKind,
    pub original_surface: String,
    pub normalized_value: String,
    pub preserved_in_target: bool,
}

/// Constrained glossary rule enforcing target surface rendering for a source phrase or brand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlossaryRule {
    pub id: String,
    pub source_term: String,
    pub target_term: String,
    pub source_lang: Option<LanguageId>,
    pub target_lang: Option<LanguageId>,
    pub case_sensitive: bool,
    pub protected_brand: bool,
    pub notes: Option<String>,
}

/// Audit record emitted when a glossary rule is satisfied or violated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlossaryViolation {
    pub rule_id: String,
    pub source_term: String,
    pub expected_target: String,
    pub observed_in_target: bool,
    pub enforcement_applied: String,
}

/// Sentence-level alignment pair inside a document translation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AlignedSegment {
    pub index: usize,
    pub source_text: String,
    pub normalized_source: String,
    pub target_text: String,
    pub transliterated_target: Option<String>,
    pub source_spans: Vec<SegmentSpan>,
    pub placeholders: Vec<PlaceholderRecord>,
    pub glossary_checks: Vec<GlossaryViolation>,
    pub confidence: f32,
    pub route_used: RoutePath,
}

/// Performance and token telemetry for a single translation call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranslationMetrics {
    pub latency_ms: f64,
    pub source_tokens: usize,
    pub target_tokens: usize,
    pub encoder_steps: usize,
    pub decoder_steps: usize,
    pub peak_arena_bytes: usize,
    pub placeholders_expected: usize,
    pub placeholders_preserved: usize,
    pub glossary_hits: usize,
    pub glossary_satisfied: usize,
}

/// Immutable provenance chain attached to every translated document and human revision.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProvenanceRecord {
    pub request_id: String,
    pub source_sha256: String,
    pub model_id: String,
    pub model_sha256: String,
    pub vocab_sha256: String,
    pub registry_revision: u32,
    pub created_at: DateTime<Utc>,
    pub revisions: Vec<RevisionEntry>,
}

/// One edit revision recorded during post-editing in the UI or CLI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevisionEntry {
    pub revision: u32,
    pub segment_index: usize,
    pub editor: String,
    pub previous_text: String,
    pub updated_text: String,
    pub reason: Option<String>,
    pub timestamp: DateTime<Utc>,
    pub entry_sha256: String,
}

impl RevisionEntry {
    /// Computes the cryptographic hash tying segment index, text transition, and timestamp.
    pub fn compute_hash(
        revision: u32,
        segment_index: usize,
        previous_text: &str,
        updated_text: &str,
        timestamp: &DateTime<Utc>,
    ) -> String {
        let mut hasher = Sha256::new();
        hasher.update(revision.to_le_bytes());
        hasher.update(segment_index.to_le_bytes());
        hasher.update(previous_text.as_bytes());
        hasher.update(b"->");
        hasher.update(updated_text.as_bytes());
        hasher.update(timestamp.to_rfc3339().as_bytes());
        hex::encode(hasher.finalize())
    }
}

/// Top-level translation request contract shared by CLI, HTTP API, and batch workers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationRequest {
    pub text: String,
    pub source_lang: Option<String>,
    pub target_lang: String,
    #[serde(default)]
    pub style: StyleHint,
    #[serde(default)]
    pub domain: DomainHint,
    #[serde(default)]
    pub route_mode: RouteMode,
    pub transliteration_policy: Option<TransliterationPolicy>,
    #[serde(default)]
    pub glossary: Vec<GlossaryRule>,
    #[serde(default)]
    pub protected_brands: Vec<String>,
    #[serde(default)]
    pub carryover_context: Vec<String>,
}

/// Full translation response contract including direct/pivot comparison when requested.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationResult {
    pub request_id: String,
    pub detected_source_lang: LanguageId,
    pub source_detection_confidence: f32,
    pub target_lang: LanguageId,
    pub status: RouteStatus,
    pub confidence: f32,
    pub translation: String,
    pub transliteration: Option<String>,
    pub route: RoutePath,
    pub pivot_comparison: Option<Box<TranslationResult>>,
    pub segments: Vec<AlignedSegment>,
    pub warnings: Vec<String>,
    pub metrics: TranslationMetrics,
    pub provenance: ProvenanceRecord,
}

/// One cell in the full language-direction capability matrix.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityCell {
    pub source: LanguageId,
    pub target: LanguageId,
    pub status: RouteStatus,
    pub hops: Vec<LanguageId>,
    pub train_pairs: usize,
    pub eval_sentences: usize,
    pub bleu: Option<f32>,
    pub chrf: Option<f32>,
    pub qe_ece: Option<f32>,
    pub numeric_preservation: Option<f32>,
    pub notes: String,
}

/// Complete tested coverage matrix published for releases and served in UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityMatrix {
    pub schema_version: String,
    pub generated_at: DateTime<Utc>,
    pub model_id: String,
    pub languages: Vec<LanguageId>,
    pub scripts: Vec<ScriptCode>,
    pub cells: Vec<CapabilityCell>,
    pub summary: BTreeMap<String, usize>,
}

/// Supported export formats preserving provenance and editable translations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Jsonl,
    Tmx,
    Tsv,
    Markdown,
}
