//! Cross-attention alignment extractor producing interpretable source-to-target
//! links and attention dispersion diagnostics for UI highlighting and QE.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttentionLink {
    pub target_index: usize,
    pub source_index: usize,
    pub weight: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlignmentMatrixReport {
    pub source_tokens: Vec<String>,
    pub target_tokens: Vec<String>,
    pub matrix: Vec<Vec<f32>>, // [target_len][source_len]
    pub hard_links: Vec<AttentionLink>,
    pub mean_entropy: f32,
    pub coverage_ratio: f32,
}

/// Computes hard max-weight alignment links, Shannon entropy, and source coverage
/// from a `[target_len][source_len]` cross-attention weight matrix.
pub fn analyze_attention_matrix(
    source_tokens: Vec<String>,
    target_tokens: Vec<String>,
    matrix: Vec<Vec<f32>>,
) -> AlignmentMatrixReport {
    let src_len = source_tokens.len();
    let mut hard_links = Vec::with_capacity(matrix.len());
    let mut covered = vec![false; src_len];
    let mut entropy_sum = 0.0f32;

    for (ti, row) in matrix.iter().enumerate() {
        let mut best_si = 0usize;
        let mut best_w = -1.0f32;
        let mut row_ent = 0.0f32;
        for (si, &w) in row.iter().enumerate() {
            if w > best_w {
                best_w = w;
                best_si = si;
            }
            if w > 1e-6 {
                row_ent -= w * w.ln();
            }
        }
        entropy_sum += row_ent;
        if best_si < src_len && best_w > 0.0 {
            covered[best_si] = true;
            hard_links.push(AttentionLink {
                target_index: ti,
                source_index: best_si,
                weight: best_w,
            });
        }
    }

    let covered_count = covered.iter().filter(|&&c| c).count();
    let coverage_ratio = if src_len > 0 {
        covered_count as f32 / src_len as f32
    } else {
        1.0
    };
    let mean_entropy = if matrix.is_empty() {
        0.0
    } else {
        entropy_sum / matrix.len() as f32
    };

    AlignmentMatrixReport {
        source_tokens,
        target_tokens,
        matrix,
        hard_links,
        mean_entropy,
        coverage_ratio,
    }
}
