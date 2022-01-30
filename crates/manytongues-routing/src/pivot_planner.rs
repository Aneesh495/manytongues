//! Multi-hop graph pathfinder ranking direct and candidate intermediate pivot paths
//! by expected confidence survival rather than defaulting blindly to single-pivot English.

use std::collections::{BinaryHeap, HashMap};
use std::cmp::Ordering;

use manytongues_spec::LanguageId;
use serde::{Deserialize, Serialize};

use crate::graph::RoutingGraph;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateRoutePath {
    pub hops: Vec<LanguageId>,
    pub compounded_confidence: f32,
    pub edge_count: usize,
}

#[derive(Clone, PartialEq)]
struct HeapState {
    score: f32,
    node: String,
    path: Vec<String>,
}

impl Eq for HeapState {}

impl Ord for HeapState {
    fn cmp(&self, other: &Self) -> Ordering {
        self.score
            .partial_cmp(&other.score)
            .unwrap_or(Ordering::Equal)
            .then_with(|| other.path.len().cmp(&self.path.len()))
    }
}

impl PartialOrd for HeapState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Searches validated edges in `graph` (up to `max_hops` edges, applying `hop_decay` per hop)
/// to find top-`k` candidate routes maximizing compounded confidence.
pub fn rank_candidate_routes(
    graph: &RoutingGraph,
    src: &LanguageId,
    tgt: &LanguageId,
    max_hops: usize,
    hop_decay: f32,
    top_k: usize,
) -> Vec<CandidateRoutePath> {
    let mut adj: HashMap<&str, Vec<(&str, f32)>> = HashMap::new();
    for ((s, t), edge) in &graph.edges {
        if edge.validated && edge.calibrated_confidence > 0.0 {
            adj.entry(s.as_str())
                .or_default()
                .push((t.as_str(), edge.calibrated_confidence));
        }
    }

    let mut heap = BinaryHeap::new();
    heap.push(HeapState {
        score: 1.0,
        node: src.0.clone(),
        path: vec![src.0.clone()],
    });

    let mut found = Vec::new();
    let mut expansions = 0usize;
    while let Some(st) = heap.pop() {
        expansions += 1;
        if expansions > 512 {
            break;
        }
        if st.node == tgt.0 && st.path.len() >= 2 {
            found.push(CandidateRoutePath {
                hops: st.path.iter().map(|s| LanguageId(s.clone())).collect(),
                compounded_confidence: st.score,
                edge_count: st.path.len() - 1,
            });
            if found.len() >= top_k {
                break;
            }
            continue;
        }
        if st.path.len() > max_hops {
            continue;
        }
        if let Some(neighbors) = adj.get(st.node.as_str()) {
            for &(next, edge_conf) in neighbors {
                if st.path.iter().any(|p| p == next) {
                    continue;
                }
                let mut next_path = st.path.clone();
                next_path.push(next.to_string());
                let step_penalty = if st.path.len() >= 2 { hop_decay } else { 1.0 };
                let next_score = (st.score * edge_conf * step_penalty).clamp(0.0, 1.0);
                heap.push(HeapState {
                    score: next_score,
                    node: next.to_string(),
                    path: next_path,
                });
            }
        }
    }

    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use manytongues_spec::LanguageRegistry;

    #[test]
    fn ranks_direct_route_above_two_hop_pivot() {
        let reg = LanguageRegistry::launch_default();
        let graph = RoutingGraph::default_launch_graph(&reg);
        let en = LanguageId::parse("eng_Latn").unwrap();
        let fr = LanguageId::parse("fra_Latn").unwrap();

        let paths = rank_candidate_routes(&graph, &en, &fr, 2, 0.90, 3);
        assert!(!paths.is_empty());
        assert_eq!(paths[0].edge_count, 1);
    }
}
