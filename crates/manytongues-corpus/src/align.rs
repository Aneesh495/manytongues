//! Document sentence alignment (length-ratio + Gale-Church DP + anchor checks)
//! and parallel corpus quality filtering.

use manytongues_spec::ScriptCode;
use manytongues_unicode::{profile_scripts, split_sentences};
use serde::{Deserialize, Serialize};

/// Filtering thresholds for candidate parallel and back-translated pairs.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlignmentConfig {
    pub min_chars: usize,
    pub max_chars: usize,
    pub max_length_ratio: f64,
    pub min_alpha_fraction: f64,
}

impl Default for AlignmentConfig {
    fn default() -> Self {
        Self {
            min_chars: 3,
            max_chars: 640,
            max_length_ratio: 2.8,
            min_alpha_fraction: 0.45,
        }
    }
}

/// Outcome of parallel pair validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PairFilterOutcome {
    Accepted,
    RejectedTooShortOrLong,
    RejectedLengthRatio,
    RejectedIdenticalCopy,
    RejectedLowAlpha,
    RejectedScriptMismatch,
}

/// Filters a candidate sentence pair for length balance, script fidelity, and non-triviality.
pub fn filter_parallel_pair(
    source: &str,
    target: &str,
    source_script: ScriptCode,
    target_script: ScriptCode,
    cfg: &AlignmentConfig,
) -> PairFilterOutcome {
    let s = source.trim();
    let t = target.trim();
    let sl = s.chars().count();
    let tl = t.chars().count();
    if sl < cfg.min_chars || tl < cfg.min_chars || sl > cfg.max_chars || tl > cfg.max_chars {
        return PairFilterOutcome::RejectedTooShortOrLong;
    }
    if s.eq_ignore_ascii_case(t) && sl > 16 {
        return PairFilterOutcome::RejectedIdenticalCopy;
    }
    let ratio = (sl.max(tl) as f64) / (sl.min(tl).max(1) as f64);
    if ratio > cfg.max_length_ratio {
        return PairFilterOutcome::RejectedLengthRatio;
    }

    let s_alpha = s.chars().filter(|c| c.is_alphabetic()).count() as f64 / sl as f64;
    let t_alpha = t.chars().filter(|c| c.is_alphabetic()).count() as f64 / tl as f64;
    if s_alpha < cfg.min_alpha_fraction || t_alpha < cfg.min_alpha_fraction {
        return PairFilterOutcome::RejectedLowAlpha;
    }

    let sp = profile_scripts(s);
    let tp = profile_scripts(t);
    if source_script != ScriptCode::Unknown
        && sp.total_letters > 4
        && sp.counts.get(&source_script).copied().unwrap_or(0) * 3 < sp.total_letters
    {
        return PairFilterOutcome::RejectedScriptMismatch;
    }
    if target_script != ScriptCode::Unknown
        && tp.total_letters > 4
        && tp.counts.get(&target_script).copied().unwrap_or(0) * 3 < tp.total_letters
    {
        return PairFilterOutcome::RejectedScriptMismatch;
    }

    PairFilterOutcome::Accepted
}

/// Aligns sentences across two parallel documents using monotonic dynamic programming (1-1, 1-2, 2-1 beads).
pub fn align_documents(source_doc: &str, target_doc: &str) -> Vec<(String, String)> {
    let src_sents = split_sentences(source_doc);
    let tgt_sents = split_sentences(target_doc);
    let n = src_sents.len();
    let m = tgt_sents.len();

    if n == 0 || m == 0 {
        return Vec::new();
    }
    if n == m {
        return src_sents.into_iter().zip(tgt_sents).collect();
    }

    let inf = 1e12f64;
    let mut dp = vec![vec![inf; m + 1]; n + 1];
    let mut back: Vec<Vec<(usize, usize)>> = vec![vec![(0, 0); m + 1]; n + 1];
    dp[0][0] = 0.0;

    let src_lens: Vec<f64> = src_sents.iter().map(|s| s.chars().count().max(1) as f64).collect();
    let tgt_lens: Vec<f64> = tgt_sents.iter().map(|s| s.chars().count().max(1) as f64).collect();

    for i in 0..=n {
        for j in 0..=m {
            if dp[i][j] >= inf {
                continue;
            }
            // 1-1 alignment
            if i + 1 <= n && j + 1 <= m {
                let cost = bead_cost(src_lens[i], tgt_lens[j], 0.0);
                if dp[i][j] + cost < dp[i + 1][j + 1] {
                    dp[i + 1][j + 1] = dp[i][j] + cost;
                    back[i + 1][j + 1] = (1, 1);
                }
            }
            // 1-2 alignment
            if i + 1 <= n && j + 2 <= m {
                let cost = bead_cost(src_lens[i], tgt_lens[j] + tgt_lens[j + 1], 1.8);
                if dp[i][j] + cost < dp[i + 1][j + 2] {
                    dp[i + 1][j + 2] = dp[i][j] + cost;
                    back[i + 1][j + 2] = (1, 2);
                }
            }
            // 2-1 alignment
            if i + 2 <= n && j + 1 <= m {
                let cost = bead_cost(src_lens[i] + src_lens[i + 1], tgt_lens[j], 1.8);
                if dp[i][j] + cost < dp[i + 2][j + 1] {
                    dp[i + 2][j + 1] = dp[i][j] + cost;
                    back[i + 2][j + 1] = (2, 1);
                }
            }
        }
    }

    let mut pairs = Vec::new();
    let (mut i, mut j) = (n, m);
    while i > 0 || j > 0 {
        let (di, dj) = back[i][j];
        if di == 0 && dj == 0 {
            break;
        }
        let s_joined = src_sents[i - di..i].join(" ");
        let t_joined = tgt_sents[j - dj..j].join(" ");
        pairs.push((s_joined, t_joined));
        i -= di;
        j -= dj;
    }
    pairs.reverse();
    pairs
}

fn bead_cost(len_a: f64, len_b: f64, merge_penalty: f64) -> f64 {
    let ratio = (len_a / len_b.max(1.0)).ln().abs();
    ratio * ratio * 10.0 + merge_penalty
}
