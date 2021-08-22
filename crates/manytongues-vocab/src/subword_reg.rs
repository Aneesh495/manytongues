//! Stochastic subword regularization (forward-filtering backward-sampling over
//! the Unigram subword lattice) for segmentation-noise robustness evaluation.

use manytongues_spec::ScriptCode;
use manytongues_unicode::normalize_for_script;

use crate::specials::SPIECE_UNDERLINE;
use crate::unigram::UnigramVocab;

/// Samples one valid subword segmentation for `text` using temperature-scaled
/// forward-filtering backward-sampling over the Unigram lattice.
pub fn sample_subword_regularization(
    vocab: &UnigramVocab,
    text: &str,
    script: ScriptCode,
    alpha: f64,
    seed: u64,
) -> Vec<u32> {
    let norm = normalize_for_script(text, script);
    if norm.is_empty() {
        return Vec::new();
    }
    let mut state = seed ^ 0x9E3779B97F4A7C15;
    if state == 0 {
        state = 1;
    }

    let mut out = Vec::new();
    for word in norm.split_whitespace() {
        if let Some(ctrl_id) = vocab.token_to_id(word)
            && vocab.is_control_id(ctrl_id)
        {
            out.push(ctrl_id);
            continue;
        }
        let sp = format!("{SPIECE_UNDERLINE}{word}");
        sample_word_lattice(vocab, &sp, alpha, &mut state, &mut out);
    }
    out
}

fn sample_word_lattice(
    vocab: &UnigramVocab,
    word: &str,
    alpha: f64,
    rng_state: &mut u64,
    out: &mut Vec<u32>,
) {
    let n = word.len();
    let mut incoming: Vec<Vec<(usize, u32, f64)>> = vec![Vec::new(); n + 1];
    let mut forward_log_sum = vec![f64::NEG_INFINITY; n + 1];
    forward_log_sum[0] = 0.0;

    for start in 0..n {
        if !word.is_char_boundary(start) || forward_log_sum[start] == f64::NEG_INFINITY {
            continue;
        }
        let mut any_match = false;
        for end in (start + 1)..=n {
            if !word.is_char_boundary(end) {
                continue;
            }
            let sub = &word[start..end];
            if let Some(id) = vocab.token_to_id(sub)
                && !vocab.is_control_id(id)
            {
                any_match = true;
                let lp = vocab.pieces[id as usize].log_prob * alpha;
                let score = forward_log_sum[start] + lp;
                forward_log_sum[end] = log_sum_exp(forward_log_sum[end], score);
                incoming[end].push((start, id, score));
            }
        }
        if !any_match {
            let ch = word[start..].chars().next().unwrap();
            let end = start + ch.len_utf8();
            let first_b = word.as_bytes()[start];
            let bid = vocab
                .token_to_id(&format!("<0x{first_b:02X}>"))
                .unwrap_or(vocab.special_ids.unk_id);
            let score = forward_log_sum[start] - 20.0 * alpha;
            forward_log_sum[end] = log_sum_exp(forward_log_sum[end], score);
            incoming[end].push((start, bid, score));
        }
    }

    // Backward sample from `n` back to `0`
    let mut seq = Vec::new();
    let mut cur = n;
    while cur > 0 {
        let edges = &incoming[cur];
        if edges.is_empty() {
            break;
        }
        let max_s = edges
            .iter()
            .map(|e| e.2)
            .fold(f64::NEG_INFINITY, f64::max);
        let weights: Vec<f64> = edges.iter().map(|e| (e.2 - max_s).exp()).collect();
        let sum_w: f64 = weights.iter().sum::<f64>().max(1e-12);
        let r = next_unit_f64(rng_state) * sum_w;
        let mut acc = 0.0;
        let mut chosen = &edges[0];
        for (edge, &w) in edges.iter().zip(weights.iter()) {
            acc += w;
            if acc >= r {
                chosen = edge;
                break;
            }
        }
        seq.push(chosen.1);
        cur = chosen.0;
    }
    seq.reverse();
    out.extend(seq);
}

fn log_sum_exp(a: f64, b: f64) -> f64 {
    if a == f64::NEG_INFINITY {
        return b;
    }
    if b == f64::NEG_INFINITY {
        return a;
    }
    let m = a.max(b);
    m + ((a - m).exp() + (b - m).exp()).ln()
}

fn next_unit_f64(state: &mut u64) -> f64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    ((*state >> 11) as f64) / ((1u64 << 53) as f64)
}
