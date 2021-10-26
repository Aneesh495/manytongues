//! Token-level Levenshtein fuzzy translation memory diff generator for interactive post-editing.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffOpKind {
    Equal,
    Insert,
    Delete,
    Replace,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffSegmentOp {
    pub kind: DiffOpKind,
    pub source_token: Option<String>,
    pub target_token: Option<String>,
}

/// Computes minimal word-level edit sequence transforming `original` into `edited`.
pub fn compute_word_diff(original: &str, edited: &str) -> Vec<DiffSegmentOp> {
    let a: Vec<&str> = original.split_whitespace().collect();
    let b: Vec<&str> = edited.split_whitespace().collect();
    let n = a.len();
    let m = b.len();

    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for i in 0..=n {
        dp[i][0] = i;
    }
    for j in 0..=m {
        dp[0][j] = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            let sub_cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            dp[i][j] = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + sub_cost);
        }
    }

    let mut ops = Vec::new();
    let (mut i, mut j) = (n, m);
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && a[i - 1] == b[j - 1] && dp[i][j] == dp[i - 1][j - 1] {
            ops.push(DiffSegmentOp {
                kind: DiffOpKind::Equal,
                source_token: Some(a[i - 1].to_string()),
                target_token: Some(b[j - 1].to_string()),
            });
            i -= 1;
            j -= 1;
        } else if i > 0 && j > 0 && dp[i][j] == dp[i - 1][j - 1] + 1 {
            ops.push(DiffSegmentOp {
                kind: DiffOpKind::Replace,
                source_token: Some(a[i - 1].to_string()),
                target_token: Some(b[j - 1].to_string()),
            });
            i -= 1;
            j -= 1;
        } else if i > 0 && dp[i][j] == dp[i - 1][j] + 1 {
            ops.push(DiffSegmentOp {
                kind: DiffOpKind::Delete,
                source_token: Some(a[i - 1].to_string()),
                target_token: None,
            });
            i -= 1;
        } else {
            ops.push(DiffSegmentOp {
                kind: DiffOpKind::Insert,
                source_token: None,
                target_token: Some(b[j - 1].to_string()),
            });
            j -= 1;
        }
    }
    ops.reverse();
    ops
}

/// Computes normalized token edit similarity `[0.0, 1.0]` between two strings.
pub fn normalized_token_similarity(a: &str, b: &str) -> f32 {
    let ops = compute_word_diff(a, b);
    if ops.is_empty() {
        return 1.0;
    }
    let eq = ops.iter().filter(|o| o.kind == DiffOpKind::Equal).count() as f32;
    eq / (ops.len() as f32)
}
