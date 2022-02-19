//! Minimum Bayes Risk (MBR) consensus selector over N-best translation hypotheses
//! maximizing expected pairwise character 4-gram F1 utility against the hypothesis pool.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MbrCandidateScore {
    pub index: usize,
    pub text: String,
    pub expected_utility: f64,
    pub prior_weight: f64,
}

fn char_4gram_multiset(s: &str) -> HashMap<Vec<char>, usize> {
    let clean: Vec<char> = s.chars().filter(|c| !c.is_whitespace()).collect();
    let mut map = HashMap::new();
    if clean.len() < 4 {
        if !clean.is_empty() {
            map.insert(clean, 1);
        }
        return map;
    }
    for win in clean.windows(4) {
        *map.entry(win.to_vec()).or_insert(0) += 1;
    }
    map
}

fn fast_char_f1(a: &HashMap<Vec<char>, usize>, b: &HashMap<Vec<char>, usize>) -> f64 {
    let tot_a: usize = a.values().sum();
    let tot_b: usize = b.values().sum();
    if tot_a == 0 || tot_b == 0 {
        return 0.0;
    }
    let mut overlap = 0usize;
    for (k, &va) in a {
        if let Some(&vb) = b.get(k) {
            overlap += va.min(vb);
        }
    }
    let prec = overlap as f64 / tot_a as f64;
    let rec = overlap as f64 / tot_b as f64;
    if prec + rec > 0.0 {
        2.0 * prec * rec / (prec + rec)
    } else {
        0.0
    }
}

/// Runs Minimum Bayes Risk (MBR) decoding selection over `(text, log_prob)` N-best outputs.
pub fn mbr_select_best(candidates: &[(String, f64)]) -> Option<MbrCandidateScore> {
    if candidates.is_empty() {
        return None;
    }
    let max_lp = candidates
        .iter()
        .map(|(_, lp)| *lp)
        .fold(f64::NEG_INFINITY, f64::max);
    let raw_probs: Vec<f64> = candidates.iter().map(|(_, lp)| (*lp - max_lp).exp()).collect();
    let norm: f64 = raw_probs.iter().sum::<f64>().max(1e-12);
    let priors: Vec<f64> = raw_probs.into_iter().map(|p| p / norm).collect();

    let grams: Vec<HashMap<Vec<char>, usize>> = candidates
        .iter()
        .map(|(txt, _)| char_4gram_multiset(txt))
        .collect();

    let mut best: Option<MbrCandidateScore> = None;
    for i in 0..candidates.len() {
        let mut utility = 0.0_f64;
        for j in 0..candidates.len() {
            let sim = if i == j {
                1.0
            } else {
                fast_char_f1(&grams[i], &grams[j])
            };
            utility += priors[j] * sim;
        }
        let item = MbrCandidateScore {
            index: i,
            text: candidates[i].0.clone(),
            expected_utility: utility,
            prior_weight: priors[i],
        };
        if best
            .as_ref()
            .map(|b| item.expected_utility > b.expected_utility)
            .unwrap_or(true)
        {
            best = Some(item);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mbr_selects_consensus_candidate_over_outlier() {
        let cands = vec![
            ("Completely unrelated outlier string".to_string(), -0.50),
            ("NovaCore réduit la latence de 34.5%".to_string(), -0.55),
            ("NovaCore réduit la latence à 34.5%".to_string(), -0.56),
        ];
        let best = mbr_select_best(&cands).unwrap();
        assert!(best.index == 1 || best.index == 2);
        assert!(best.expected_utility > 0.55);
    }
}
