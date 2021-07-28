//! Language auto-detection, directed pair/pivot graph routing, constrained glossary
//! matching & jargon file parsing, and document-boundary carryover memory.

pub mod carryover;
pub mod detect;
pub mod glossary;
pub mod graph;

pub use carryover::{CarryoverEntry, CarryoverWindow};
pub use detect::{detect_language, DetectionCandidate, LanguageDetection};
pub use glossary::{
    apply_glossary_constraints, parse_glossary_json, parse_glossary_tsv_or_csv,
    prepare_glossary_substitutions, GlossaryPlan,
};
pub use graph::{PairEdge, RouteDecision, RoutingGraph};
