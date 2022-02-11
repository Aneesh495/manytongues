//! Bipartite word-to-word & phrase-span alignment extraction from cross-attention weights
//! and character overlap priors for interpretable segment alignment matrices.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordAlignmentEdge {
    pub source_index: usize,
    pub target_index: usize,
    pub source_word: String,
    pub target_word: String,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BipartiteAlignmentResult {
    pub source_words: Vec<String>,
    pub target_words: Vec<String>,
    pub edges: Vec<WordAlignmentEdge>,
    pub fertility_coverage: f64,
}

fn dice_char_similarity(a: &str, b: &str) -> f64 {
    let al: Vec<char> = a.to_lowercase().chars().collect();
    let bl: Vec<char> = b.to_lowercase().chars().collect();
    if al.is_empty() || bl.is_empty() {
        return 0.0;
    }
    if al == bl {
        return 1.0;
    }
    if al.len() < 2 || bl.len() < 2 {
        return if al[0] == bl[0] { 0.7 } else { 0.0 };
    }
    let aset: std::collections::HashSet<(char, char)> = al.windows(2).map(|w| (w[0], w[1])).collect();
    let bset: std::collections::HashSet<(char, char)> = bl.windows(2).map(|w| (w[0], w[1])).collect();
    let inter = aset.intersection(&bset).count();
    (2.0 * inter as f64) / ((aset.len() + bset.len()) as f64)
}

/// Computes grow-diag-style sparse word alignment links between `source_text` and
/// `target_text`, optionally fused with neural cross-attention matrix `[tgt_words][src_words]`.
pub fn extract_bipartite_alignment(
    source_text: &str,
    target_text: &str,
    attn_matrix: Option<&[Vec<f64>]>,
) -> BipartiteAlignmentResult {
    let src_words: Vec<String> = source_text.split_whitespace().map(|s| s.to_string()).collect();
    let tgt_words: Vec<String> = target_text.split_whitespace().map(|s| s.to_string()).collect();

    if src_words.is_empty() || tgt_words.is_empty() {
        return BipartiteAlignmentResult {
            source_words: src_words,
            target_words: tgt_words,
            edges: Vec::new(),
            fertility_coverage: 0.0,
        };
    }

    let n_s = src_words.len();
    let n_t = tgt_words.len();
    let mut edges = Vec::new();
    let mut aligned_src = std::collections::HashSet::new();

    for (ti, tw) in tgt_words.iter().enumerate() {
        let rel_t = ti as f64 / n_t.max(1) as f64;
        let mut best_si = 0usize;
        let mut best_score = -1.0_f64;

        for (si, sw) in src_words.iter().enumerate() {
            let rel_s = si as f64 / n_s.max(1) as f64;
            let pos_prior = (-(rel_s - rel_t).powi(2) * 3.5).exp();
            let lex_prior = dice_char_similarity(sw, tw);
            let attn_val = attn_matrix
                .and_then(|m| m.get(ti))
                .and_then(|row| row.get(si))
                .copied()
                .unwrap_or(0.5);

            // Preserve digits/brands with strong identity bias
            let exact_num_or_brand = sw == tw && (sw.chars().any(|c| c.is_ascii_digit()) || sw.chars().any(|c| c.is_uppercase()));
            let score = if exact_num_or_brand {
                0.98
            } else {
                0.40 * lex_prior + 0.30 * pos_prior + 0.30 * attn_val
            };

            if score > best_score {
                best_score = score;
                best_si = si;
            }
        }

        if best_score >= 0.25 {
            aligned_src.insert(best_si);
            edges.push(WordAlignmentEdge {
                source_index: best_si,
                target_index: ti,
                source_word: src_words[best_si].clone(),
                target_word: tw.clone(),
                score: best_score,
            });
        }
    }

    let fertility_coverage = aligned_src.len() as f64 / n_s.max(1) as f64;
    BipartiteAlignmentResult {
        source_words: src_words,
        target_words: tgt_words,
        edges,
        fertility_coverage,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligns_preserved_quantities_and_cognates_reliably() {
        let aln = extract_bipartite_alignment(
            "NovaCore reduces latency 34.5%",
            "NovaCore réduit latence 34.5%",
            None,
        );
        assert_eq!(aln.source_words.len(), 4);
        assert!(aln.fertility_coverage >= 0.75);
        assert!(aln.edges.iter().any(|e| e.source_word == "34.5%" && e.target_word == "34.5%"));
    }
}
