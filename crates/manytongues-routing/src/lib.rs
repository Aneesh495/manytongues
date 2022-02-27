//! Language auto-detection, directed pair/pivot graph routing, constrained glossary
//! matching & jargon file parsing, and document-boundary carryover memory.

pub mod abstain;
pub mod agreement;
pub mod calque_guard;
pub mod carryover;
pub mod context_rerank;
pub mod detect;
pub mod discourse_rules;
pub mod domain_glossary;
pub mod domain_policy;
pub mod domain_rerank;
pub mod error_prop;
pub mod fuzzy_match;
pub mod glossary;
pub mod glossary_compiler;
pub mod graph;
pub mod heuristic_reranker;
pub mod pivot_planner;
pub mod route_explainer;
pub mod script_policy;
pub mod terminology_match;

pub use abstain::{evaluate_abstention, AbstentionDecision};
pub use agreement::{audit_contextual_agreement, AgreementAudit, RegisterPolarity};
pub use calque_guard::{detect_false_friends, rules_for_pair, CalqueAlert, FalseFriendRule};
pub use carryover::{CarryoverEntry, CarryoverWindow};
pub use context_rerank::{rerank_with_document_context, ContextRerankResult};
pub use detect::{detect_language, DetectionCandidate, LanguageDetection};
pub use discourse_rules::{
    audit_document_register_continuity, inspect_discourse_register, DiscourseRegisterReport,
    PronounRegister,
};
pub use domain_glossary::{default_domain_glossary, merge_glossaries_prefer_user};
pub use domain_policy::{check_domain_policy, policy_for_domain, DomainPolicyRule, PolicyComplianceCheck};
pub use domain_rerank::{score_domain_alignment, DomainAlignmentScore};
pub use error_prop::{estimate_pivot_degradation, script_distance_factor, PivotErrorEstimate};
pub use fuzzy_match::{compute_word_diff, normalized_token_similarity, DiffOpKind, DiffSegmentOp};
pub use glossary::{
    apply_glossary_constraints, parse_glossary_json, parse_glossary_tsv_or_csv,
    prepare_glossary_substitutions, GlossaryPlan,
};
pub use glossary_compiler::{CompiledGlossaryIndex, CompiledGlossaryMatch};
pub use graph::{PairEdge, RouteDecision, RoutingGraph};
pub use heuristic_reranker::{
    rerank_nbest_candidates, score_hypothesis_candidate, RerankWeights, ScoredHypothesisCandidate,
};
pub use pivot_planner::{rank_candidate_routes, CandidateRoutePath};
pub use route_explainer::{explain_route_decision, RouteExplanation};
pub use script_policy::{resolve_pair_rendering_policy, PairRenderingPolicy};
pub use terminology_match::{match_glossary_with_morphology, MorphologyGlossaryHit};
