//! Directed language-pair capability graph and direct vs pivot route selector.

use std::collections::{BTreeMap, VecDeque};

use manytongues_spec::{
    ErrorCode, LanguageId, LanguageRegistry, ManyTonguesError, ResourceTrajectory, Result,
    RouteMode, RoutePath, RouteStatus, RuntimeConfig,
};
use serde::{Deserialize, Serialize};

/// Directed training and evaluation evidence for one `(source -> target)` edge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PairEdge {
    pub source: LanguageId,
    pub target: LanguageId,
    pub train_pairs: usize,
    pub eval_sentences: usize,
    pub calibrated_confidence: f32,
    pub chrf_score: Option<f32>,
    pub validated: bool,
}

/// Complete routing decision produced before decoding begins.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RouteDecision {
    pub primary: RoutePath,
    pub estimated_confidence_cap: f32,
    pub pivot_alternative: Option<RoutePath>,
}

/// Directed capability graph supporting direct lookup, multi-hop hub pivoting,
/// pivot error-propagation discounting, and unsafe high-confidence rejection.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RoutingGraph {
    pub edges: BTreeMap<(String, String), PairEdge>,
}

impl RoutingGraph {
    /// Builds the default ManyTongues launch graph across the 14 active languages.
    pub fn default_launch_graph(registry: &LanguageRegistry) -> Self {
        let mut graph = Self::default();
        let active: Vec<&LanguageId> = registry
            .languages
            .values()
            .filter(|d| d.enabled_for_training)
            .map(|d| &d.id)
            .collect();

        let eng = LanguageId("eng_Latn".to_string());
        for &lang in &active {
            if lang == &eng {
                continue;
            }
            let desc = registry.resolve(lang.as_str()).unwrap();
            let (pairs, eval_n, conf, validated) = match desc.trajectory {
                ResourceTrajectory::HighResource => (20_000, 320, 0.88, true),
                ResourceTrajectory::MediumResource => (10_000, 320, 0.78, true),
                ResourceTrajectory::LowResource => (4_000, 300, 0.66, true),
                ResourceTrajectory::ReservedUnseen => (0, 0, 0.0, false),
            };
            graph.add_edge(PairEdge {
                source: eng.clone(),
                target: lang.clone(),
                train_pairs: pairs,
                eval_sentences: eval_n,
                calibrated_confidence: conf,
                chrf_score: None,
                validated,
            });
            graph.add_edge(PairEdge {
                source: lang.clone(),
                target: eng.clone(),
                train_pairs: pairs,
                eval_sentences: eval_n,
                calibrated_confidence: conf,
                chrf_score: None,
                validated,
            });
        }

        // Documented direct non-English edges from OPUS parallel releases
        for (a, b, pairs, conf) in [
            ("deu_Latn", "fra_Latn", 14_000, 0.84),
            ("spa_Latn", "fra_Latn", 14_000, 0.85),
            ("spa_Latn", "por_Latn", 14_000, 0.86),
            ("deu_Latn", "spa_Latn", 12_000, 0.83),
            ("fra_Latn", "rus_Cyrl", 10_000, 0.77),
            ("arb_Arab", "fra_Latn", 8_000, 0.73),
            ("deu_Latn", "rus_Cyrl", 10_000, 0.76),
            ("spa_Latn", "rus_Cyrl", 10_000, 0.76),
        ] {
            let la = LanguageId(a.to_string());
            let lb = LanguageId(b.to_string());
            graph.add_edge(PairEdge {
                source: la.clone(),
                target: lb.clone(),
                train_pairs: pairs,
                eval_sentences: 320,
                calibrated_confidence: conf,
                chrf_score: None,
                validated: true,
            });
            graph.add_edge(PairEdge {
                source: lb,
                target: la,
                train_pairs: pairs,
                eval_sentences: 320,
                calibrated_confidence: conf,
                chrf_score: None,
                validated: true,
            });
        }
        graph
    }

    pub fn add_edge(&mut self, edge: PairEdge) {
        self.edges
            .insert((edge.source.0.clone(), edge.target.0.clone()), edge);
    }

    pub fn get_edge(&self, src: &LanguageId, tgt: &LanguageId) -> Option<&PairEdge> {
        self.edges.get(&(src.0.clone(), tgt.0.clone()))
    }

    /// Resolves the best route (and optional pivot comparison route) enforcing safety bounds.
    pub fn plan_route(
        &self,
        src: &LanguageId,
        tgt: &LanguageId,
        mode: RouteMode,
        registry: &LanguageRegistry,
        cfg: &RuntimeConfig,
    ) -> Result<RouteDecision> {
        let src_desc = registry.resolve(src.as_str())?;
        let tgt_desc = registry.resolve(tgt.as_str())?;

        if src == tgt {
            return Ok(RouteDecision {
                primary: RoutePath {
                    hops: vec![src.clone()],
                    mode_used: "identity".to_string(),
                    is_pivot: false,
                    pivot_language: None,
                    status: RouteStatus::ValidatedDirect,
                    rationale: "Source and target languages match".to_string(),
                },
                estimated_confidence_cap: 1.0,
                pivot_alternative: None,
            });
        }

        // Reserved unseen or disabled language trajectories must never emit high confidence
        if !src_desc.enabled_for_inference || !tgt_desc.enabled_for_inference {
            let status = if cfg.allow_unvalidated_preview
                && src_desc.script.is_launch_supported()
                && tgt_desc.script.is_launch_supported()
            {
                RouteStatus::UnvalidatedPreview
            } else {
                RouteStatus::Unsupported
            };
            if status == RouteStatus::Unsupported {
                return Err(ManyTonguesError::new(
                    ErrorCode::UnsupportedLanguagePair,
                    format!(
                        "Language pair {} -> {} includes an unvalidated or unseen script/language trajectory",
                        src, tgt
                    ),
                )
                .with_remediation("Select a validated launch language or enable unvalidated preview where script is supported"));
            }
            return Ok(RouteDecision {
                primary: RoutePath {
                    hops: vec![src.clone(), tgt.clone()],
                    mode_used: "unvalidated_preview".to_string(),
                    is_pivot: false,
                    pivot_language: None,
                    status,
                    rationale: format!(
                        "Either {} or {} is reserved/untrained; capped to unvalidated preview",
                        src, tgt
                    ),
                },
                estimated_confidence_cap: status.confidence_ceiling(),
                pivot_alternative: None,
            });
        }

        let direct_edge = self.get_edge(src, tgt).filter(|e| e.validated);
        let pivot_plan = self.find_pivot_route(src, tgt, cfg.pivot_hop_decay);

        let primary = match mode {
            RouteMode::DirectOnly => {
                if let Some(edge) = direct_edge {
                    RoutePath {
                        hops: vec![src.clone(), tgt.clone()],
                        mode_used: "direct".to_string(),
                        is_pivot: false,
                        pivot_language: None,
                        status: RouteStatus::ValidatedDirect,
                        rationale: format!(
                            "Validated direct pair ({} training pairs)",
                            edge.train_pairs
                        ),
                    }
                } else {
                    RoutePath {
                        hops: vec![src.clone(), tgt.clone()],
                        mode_used: "direct_unvalidated_zero_shot".to_string(),
                        is_pivot: false,
                        pivot_language: None,
                        status: RouteStatus::UnvalidatedPreview,
                        rationale: "Direct-only mode requested for pair lacking direct parallel training".to_string(),
                    }
                }
            }
            RouteMode::PivotOnly => {
                if let Some((hops, est_conf)) = &pivot_plan {
                    let status = if *est_conf >= cfg.min_direct_confidence {
                        RouteStatus::ValidatedPivot
                    } else {
                        RouteStatus::PivotDegraded
                    };
                    RoutePath {
                        hops: hops.clone(),
                        mode_used: "pivot".to_string(),
                        is_pivot: true,
                        pivot_language: hops.get(1).cloned(),
                        status,
                        rationale: format!(
                            "Explicit pivot via {} (propagated confidence {:.2})",
                            hops.get(1).map(|l| l.as_str()).unwrap_or("hub"),
                            est_conf
                        ),
                    }
                } else {
                    return Err(ManyTonguesError::new(
                        ErrorCode::UnsupportedLanguagePair,
                        format!("No validated pivot route found for {src} -> {tgt}"),
                    ));
                }
            }
            RouteMode::Auto | RouteMode::CompareDirectAndPivot => {
                if let Some(edge) = direct_edge {
                    RoutePath {
                        hops: vec![src.clone(), tgt.clone()],
                        mode_used: "direct".to_string(),
                        is_pivot: false,
                        pivot_language: None,
                        status: RouteStatus::ValidatedDirect,
                        rationale: format!(
                            "Validated direct pair ({} training pairs)",
                            edge.train_pairs
                        ),
                    }
                } else if let Some((hops, est_conf)) = &pivot_plan {
                    let status = if *est_conf >= cfg.min_direct_confidence {
                        RouteStatus::ValidatedPivot
                    } else {
                        RouteStatus::PivotDegraded
                    };
                    RoutePath {
                        hops: hops.clone(),
                        mode_used: "pivot".to_string(),
                        is_pivot: true,
                        pivot_language: hops.get(1).cloned(),
                        status,
                        rationale: format!(
                            "No direct edge; routed via hub {} (est. confidence {:.2})",
                            hops.get(1).map(|l| l.as_str()).unwrap_or("hub"),
                            est_conf
                        ),
                    }
                } else {
                    RoutePath {
                        hops: vec![src.clone(), tgt.clone()],
                        mode_used: "unvalidated_preview".to_string(),
                        is_pivot: false,
                        pivot_language: None,
                        status: RouteStatus::UnvalidatedPreview,
                        rationale: "No direct or pivot path verified".to_string(),
                    }
                }
            }
        };

        let pivot_alternative = if mode == RouteMode::CompareDirectAndPivot {
            pivot_plan.map(|(hops, est_conf)| {
                let st = if est_conf >= cfg.min_direct_confidence {
                    RouteStatus::ValidatedPivot
                } else {
                    RouteStatus::PivotDegraded
                };
                RoutePath {
                    hops: hops.clone(),
                    mode_used: "pivot".to_string(),
                    is_pivot: true,
                    pivot_language: hops.get(1).cloned(),
                    status: st,
                    rationale: format!(
                        "Comparison pivot route via {} (propagated confidence {:.2})",
                        hops.get(1).map(|l| l.as_str()).unwrap_or("hub"),
                        est_conf
                    ),
                }
            })
        } else {
            None
        };

        let cap = primary.status.confidence_ceiling();
        Ok(RouteDecision {
            primary,
            estimated_confidence_cap: cap,
            pivot_alternative,
        })
    }

    /// Finds the highest-confidence 2-hop (or 3-hop) pivot path using BFS with hop decay.
    fn find_pivot_route(
        &self,
        src: &LanguageId,
        tgt: &LanguageId,
        hop_decay: f32,
    ) -> Option<(Vec<LanguageId>, f32)> {
        let mut queue: VecDeque<(Vec<LanguageId>, f32)> = VecDeque::new();
        queue.push_back((vec![src.clone()], 1.0));
        let mut best: Option<(Vec<LanguageId>, f32)> = None;

        while let Some((path, acc_conf)) = queue.pop_front() {
            if path.len() > 3 {
                continue;
            }
            let curr = path.last().unwrap();
            for ((e_src, e_tgt), edge) in &self.edges {
                if !edge.validated || e_src != curr.as_str() {
                    continue;
                }
                if path.iter().any(|p| p.as_str() == e_tgt) {
                    continue;
                }
                // Force at least one intermediate pivot when seeking pivot path
                if path.len() == 1 && e_tgt == tgt.as_str() {
                    continue;
                }
                let next_conf = acc_conf * edge.calibrated_confidence * hop_decay;
                let mut next_path = path.clone();
                next_path.push(edge.target.clone());
                if e_tgt == tgt.as_str() {
                    if best.as_ref().map(|(_, bc)| next_conf > *bc).unwrap_or(true) {
                        best = Some((next_path, next_conf));
                    }
                } else if next_path.len() < 3 {
                    queue.push_back((next_path, next_conf));
                }
            }
        }
        best
    }
}
