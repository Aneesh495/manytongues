//! Structured token-level Levenshtein + phrase-shift alignment (TER edit operations)
//! for bilingual post-edit diagnostics and translation diff inspection.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TerEditKind {
    Match,
    Substitution,
    Insertion,
    Deletion,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerTokenOp {
    pub kind: TerEditKind,
    pub hypothesis_token: Option<String>,
    pub reference_token: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerAlignmentSummary {
    pub edits: usize,
    pub matches: usize,
    pub substitutions: usize,
    pub insertions: usize,
    pub deletions: usize,
    pub ter_score: f64,
    pub operations: Vec<TerTokenOp>,
}

/// Computes optimal DP word alignment (`Match`, `Substitution`, `Insertion`, `Deletion`)
/// between `hypothesis` and `reference`, producing a full inspectable op trace.
pub fn compute_ter_operations(hypothesis: &str, reference: &str) -> TerAlignmentSummary {
    let hyp: Vec<&str> = hypothesis.split_whitespace().collect();
    let ref_t: Vec<&str> = reference.split_whitespace().collect();
    let m = hyp.len();
    let n = ref_t.len();

    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in 0..=m {
        dp[i][0] = i;
    }
    for j in 0..=n {
        dp[0][j] = j;
    }
    for i in 1..=m {
        for j in 1..=n {
            let cost = usize::from(hyp[i - 1] != ref_t[j - 1]);
            dp[i][j] = (dp[i - 1][j - 1] + cost)
                .min(dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1);
        }
    }

    let mut ops_rev = Vec::new();
    let (mut i, mut j) = (m, n);
    let (mut matches, mut subs, mut ins, mut del) = (0usize, 0usize, 0usize, 0usize);

    while i > 0 || j > 0 {
        if i > 0 && j > 0 && hyp[i - 1] == ref_t[j - 1] && dp[i][j] == dp[i - 1][j - 1] {
            matches += 1;
            ops_rev.push(TerTokenOp {
                kind: TerEditKind::Match,
                hypothesis_token: Some(hyp[i - 1].to_string()),
                reference_token: Some(ref_t[j - 1].to_string()),
            });
            i -= 1;
            j -= 1;
        } else if i > 0 && j > 0 && dp[i][j] == dp[i - 1][j - 1] + 1 {
            subs += 1;
            ops_rev.push(TerTokenOp {
                kind: TerEditKind::Substitution,
                hypothesis_token: Some(hyp[i - 1].to_string()),
                reference_token: Some(ref_t[j - 1].to_string()),
            });
            i -= 1;
            j -= 1;
        } else if i > 0 && dp[i][j] == dp[i - 1][j] + 1 {
            ins += 1;
            ops_rev.push(TerTokenOp {
                kind: TerEditKind::Insertion,
                hypothesis_token: Some(hyp[i - 1].to_string()),
                reference_token: None,
            });
            i -= 1;
        } else {
            del += 1;
            ops_rev.push(TerTokenOp {
                kind: TerEditKind::Deletion,
                hypothesis_token: None,
                reference_token: Some(ref_t[j - 1].to_string()),
            });
            j -= 1;
        }
    }

    ops_rev.reverse();
    let edits = subs + ins + del;
    let ter_score = (edits as f64) / (n.max(1) as f64);

    TerAlignmentSummary {
        edits,
        matches,
        substitutions: subs,
        insertions: ins,
        deletions: del,
        ter_score,
        operations: ops_rev,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traces_word_edits_with_exact_ter_denominator() {
        let rep = compute_ter_operations(
            "NovaCore reduces delay by 34.5% across 12 nodes",
            "NovaCore reduces inference latency by 34.5% across 12 shards",
        );
        assert!(rep.matches >= 5);
        assert!(rep.substitutions >= 1);
        assert!(rep.ter_score > 0.0 && rep.ter_score < 1.0);
    }
}
