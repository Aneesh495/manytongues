//! From-scratch machine translation metrics: BLEU-4, chrF++, TER, and numeric preservation.

use std::collections::{BTreeMap, HashMap};

use manytongues_spec::ScriptCode;
use manytongues_unicode::placeholders::{extract_placeholders, normalize_numeral_digits};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusScoreSummary {
    pub num_sentences: usize,
    pub bleu4: f64,
    pub chrf_pp: f64,
    pub ter: f64,
    pub numeric_preservation: f64,
}

/// Tokenizes text for BLEU scoring by separating punctuation cleanly across Unicode scripts.
pub fn bleu_tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    for ch in text.trim().chars() {
        if ch.is_whitespace() {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
        } else if ch.is_alphanumeric() {
            cur.push(ch);
        } else {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            tokens.push(ch.to_string());
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
}

/// Computes corpus-level BLEU-4 (0..100 scale) across `(hypothesis, reference)` pairs.
pub fn compute_corpus_bleu(pairs: &[(String, String)]) -> f64 {
    if pairs.is_empty() {
        return 0.0;
    }
    let mut clipped_hits = [0usize; 4];
    let mut total_cands = [0usize; 4];
    let mut hyp_len = 0usize;
    let mut ref_len = 0usize;

    for (hyp, rref) in pairs {
        let h_toks = bleu_tokenize(hyp);
        let r_toks = bleu_tokenize(rref);
        hyp_len += h_toks.len();
        ref_len += r_toks.len();

        for n in 1..=4 {
            if h_toks.len() < n {
                continue;
            }
            let mut ref_counts: HashMap<Vec<String>, usize> = HashMap::new();
            if r_toks.len() >= n {
                for w in r_toks.windows(n) {
                    *ref_counts.entry(w.to_vec()).or_insert(0) += 1;
                }
            }
            let mut hyp_counts: HashMap<Vec<String>, usize> = HashMap::new();
            for w in h_toks.windows(n) {
                *hyp_counts.entry(w.to_vec()).or_insert(0) += 1;
                total_cands[n - 1] += 1;
            }
            for (ng, h_cnt) in hyp_counts {
                let r_cnt = ref_counts.get(&ng).copied().unwrap_or(0);
                clipped_hits[n - 1] += h_cnt.min(r_cnt);
            }
        }
    }

    if hyp_len == 0 || total_cands[0] == 0 {
        return 0.0;
    }

    let bp = if hyp_len > ref_len {
        1.0
    } else {
        (1.0 - (ref_len as f64 / hyp_len.max(1) as f64)).exp()
    };

    let mut log_sum = 0.0f64;
    for n in 0..4 {
        let num = clipped_hits[n] as f64;
        let den = total_cands[n].max(1) as f64;
        // Micro-smoothing when higher-order corpus matches are zero on small slices
        let p = if num > 0.0 {
            num / den
        } else {
            (0.1 / den).max(1e-9)
        };
        log_sum += 0.25 * p.ln();
    }

    100.0 * bp * log_sum.exp()
}

/// Computes smoothed sentence-level BLEU-4 (0..100 scale) using Chen & Cherry +1 smoothing.
pub fn compute_sentence_bleu(hyp: &str, rref: &str) -> f64 {
    let h_toks = bleu_tokenize(hyp);
    let r_toks = bleu_tokenize(rref);
    if h_toks.is_empty() || r_toks.is_empty() {
        return 0.0;
    }
    let bp = if h_toks.len() > r_toks.len() {
        1.0
    } else {
        (1.0 - (r_toks.len() as f64 / h_toks.len() as f64)).exp()
    };

    let mut log_sum = 0.0f64;
    for n in 1..=4 {
        let mut ref_counts: HashMap<Vec<String>, usize> = HashMap::new();
        if r_toks.len() >= n {
            for w in r_toks.windows(n) {
                *ref_counts.entry(w.to_vec()).or_insert(0) += 1;
            }
        }
        let mut hyp_counts: HashMap<Vec<String>, usize> = HashMap::new();
        let mut total = 0usize;
        if h_toks.len() >= n {
            for w in h_toks.windows(n) {
                *hyp_counts.entry(w.to_vec()).or_insert(0) += 1;
                total += 1;
            }
        }
        let mut clipped = 0usize;
        for (ng, hc) in hyp_counts {
            clipped += hc.min(ref_counts.get(&ng).copied().unwrap_or(0));
        }
        let p = if n == 1 {
            (clipped as f64) / (total.max(1) as f64)
        } else {
            ((clipped + 1) as f64) / ((total + 1) as f64)
        };
        if p <= 0.0 {
            return 0.0;
        }
        log_sum += 0.25 * p.ln();
    }

    100.0 * bp * log_sum.exp()
}

/// Computes chrF++ (0..100 scale, character 1..6-grams + word 1..2-grams, beta=2.0).
pub fn compute_chrf_pp(pairs: &[(String, String)]) -> f64 {
    if pairs.is_empty() {
        return 0.0;
    }
    let beta_sq = 4.0f64;
    let mut sum_f = 0.0f64;

    for (hyp, rref) in pairs {
        let h_chars: Vec<char> = hyp.chars().filter(|c| !c.is_whitespace()).collect();
        let r_chars: Vec<char> = rref.chars().filter(|c| !c.is_whitespace()).collect();
        let h_words = bleu_tokenize(hyp);
        let r_words = bleu_tokenize(rref);

        let mut prec_sum = 0.0f64;
        let mut rec_sum = 0.0f64;
        let mut active_orders = 0usize;

        for n in 1..=6 {
            let (p, r) = ngram_pr_chars(&h_chars, &r_chars, n);
            if h_chars.len() >= n || r_chars.len() >= n {
                prec_sum += p;
                rec_sum += r;
                active_orders += 1;
            }
        }
        for n in 1..=2 {
            let (p, r) = ngram_pr_words(&h_words, &r_words, n);
            if h_words.len() >= n || r_words.len() >= n {
                prec_sum += p;
                rec_sum += r;
                active_orders += 1;
            }
        }

        if active_orders > 0 {
            let avg_p = prec_sum / active_orders as f64;
            let avg_r = rec_sum / active_orders as f64;
            let denom = beta_sq * avg_p + avg_r;
            let f = if denom > 0.0 {
                (1.0 + beta_sq) * avg_p * avg_r / denom
            } else {
                0.0
            };
            sum_f += f;
        }
    }

    100.0 * sum_f / pairs.len() as f64
}

fn ngram_pr_chars(h: &[char], r: &[char], n: usize) -> (f64, f64) {
    if h.len() < n || r.len() < n {
        return (0.0, 0.0);
    }
    let mut hc: BTreeMap<String, usize> = BTreeMap::new();
    let mut rc: BTreeMap<String, usize> = BTreeMap::new();
    for w in h.windows(n) {
        *hc.entry(w.iter().collect()).or_insert(0) += 1;
    }
    for w in r.windows(n) {
        *rc.entry(w.iter().collect()).or_insert(0) += 1;
    }
    let mut overlap = 0usize;
    for (k, c1) in &hc {
        if let Some(c2) = rc.get(k) {
            overlap += (*c1).min(*c2);
        }
    }
    let p = overlap as f64 / h.windows(n).len().max(1) as f64;
    let rec = overlap as f64 / r.windows(n).len().max(1) as f64;
    (p, rec)
}

fn ngram_pr_words(h: &[String], r: &[String], n: usize) -> (f64, f64) {
    if h.len() < n || r.len() < n {
        return (0.0, 0.0);
    }
    let mut hc: HashMap<Vec<String>, usize> = HashMap::new();
    let mut rc: HashMap<Vec<String>, usize> = HashMap::new();
    for w in h.windows(n) {
        *hc.entry(w.to_vec()).or_insert(0) += 1;
    }
    for w in r.windows(n) {
        *rc.entry(w.to_vec()).or_insert(0) += 1;
    }
    let mut overlap = 0usize;
    for (k, c1) in &hc {
        if let Some(c2) = rc.get(k) {
            overlap += (*c1).min(*c2);
        }
    }
    let p = overlap as f64 / h.windows(n).len().max(1) as f64;
    let rec = overlap as f64 / r.windows(n).len().max(1) as f64;
    (p, rec)
}

/// Computes normalized token edit distance (TER-like score, 0.0 = exact match).
pub fn compute_ter(pairs: &[(String, String)]) -> f64 {
    if pairs.is_empty() {
        return 0.0;
    }
    let mut total_edits = 0usize;
    let mut total_ref_len = 0usize;
    for (hyp, rref) in pairs {
        let ht = bleu_tokenize(hyp);
        let rt = bleu_tokenize(rref);
        total_edits += levenshtein(&ht, &rt);
        total_ref_len += rt.len().max(1);
    }
    total_edits as f64 / total_ref_len.max(1) as f64
}

fn levenshtein<T: PartialEq>(a: &[T], b: &[T]) -> usize {
    let n = a.len();
    let m = b.len();
    let mut dp: Vec<usize> = (0..=m).collect();
    for i in 1..=n {
        let mut prev = dp[0];
        dp[0] = i;
        for j in 1..=m {
            let temp = dp[j];
            let cost = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            dp[j] = (dp[j] + 1).min(dp[j - 1] + 1).min(prev + cost);
            prev = temp;
        }
    }
    dp[m]
}

/// Computes fraction of source numeric/currency values preserved in hypothesis.
pub fn compute_numeric_preservation(pairs: &[(String, String)]) -> f64 {
    let mut total = 0usize;
    let mut preserved = 0usize;
    for (src, hyp) in pairs {
        let ext = extract_placeholders(src, ScriptCode::Unknown, &[]);
        let norm_hyp = normalize_numeral_digits(hyp);
        for rec in ext.map.records {
            total += 1;
            if norm_hyp.contains(&rec.normalized_value) || hyp.contains(&rec.original_surface) {
                preserved += 1;
            }
        }
    }
    if total == 0 {
        1.0
    } else {
        preserved as f64 / total as f64
    }
}
