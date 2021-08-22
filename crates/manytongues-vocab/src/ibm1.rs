//! From-scratch IBM Model 1 Expectation-Maximization lexical translation trainer,
//! symmetrized word alignment, and bilingual lexicon extractor.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

/// Bilingual lexical entry learned via IBM Model 1 EM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LexiconEntry {
    pub source_word: String,
    pub target_word: String,
    pub forward_prob: f64,
    pub backward_prob: f64,
    pub harmonic_score: f64,
}

/// Trained IBM Model 1 translation probability table `t(target | source)`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IbmModel1 {
    pub probs: HashMap<String, HashMap<String, f64>>,
    pub iterations: usize,
}

impl IbmModel1 {
    /// Trains IBM Model 1 via `iterations` EM passes over parallel tokenized sentences.
    pub fn train(pairs: &[(Vec<String>, Vec<String>)], iterations: usize) -> Self {
        let mut cooccur: HashMap<String, HashMap<String, f64>> = HashMap::new();
        for (src, tgt) in pairs {
            let mut s_with_null = Vec::with_capacity(src.len() + 1);
            s_with_null.push("<NULL>".to_string());
            s_with_null.extend(src.iter().cloned());
            for sw in &s_with_null {
                let entry = cooccur.entry(sw.clone()).or_default();
                for tw in tgt {
                    entry.entry(tw.clone()).or_insert(1.0);
                }
            }
        }

        // Uniform initialization
        let mut t: HashMap<String, HashMap<String, f64>> = HashMap::with_capacity(cooccur.len());
        for (sw, tgts) in cooccur {
            let init_p = 1.0 / (tgts.len().max(1) as f64);
            let mut map = HashMap::with_capacity(tgts.len());
            for tw in tgts.keys() {
                map.insert(tw.clone(), init_p);
            }
            t.insert(sw, map);
        }

        for _ in 0..iterations.max(1) {
            let mut count: HashMap<String, HashMap<String, f64>> = HashMap::new();
            let mut total_s: HashMap<String, f64> = HashMap::new();

            for (src, tgt) in pairs {
                let mut s_with_null = Vec::with_capacity(src.len() + 1);
                s_with_null.push("<NULL>".to_string());
                s_with_null.extend(src.iter().cloned());

                for tw in tgt {
                    let mut z = 0.0f64;
                    for sw in &s_with_null {
                        z += t
                            .get(sw)
                            .and_then(|m| m.get(tw))
                            .copied()
                            .unwrap_or(1e-7);
                    }
                    let inv_z = 1.0 / z.max(1e-12);
                    for sw in &s_with_null {
                        let p = t
                            .get(sw)
                            .and_then(|m| m.get(tw))
                            .copied()
                            .unwrap_or(1e-7);
                        let delta = p * inv_z;
                        *count
                            .entry(sw.clone())
                            .or_default()
                            .entry(tw.clone())
                            .or_insert(0.0) += delta;
                        *total_s.entry(sw.clone()).or_insert(0.0) += delta;
                    }
                }
            }

            for (sw, tgts) in count {
                let denom = total_s.get(&sw).copied().unwrap_or(1.0).max(1e-12);
                let row = t.entry(sw).or_default();
                for (tw, cnt) in tgts {
                    row.insert(tw, (cnt / denom).max(1e-9));
                }
            }
        }

        Self {
            probs: t,
            iterations,
        }
    }

    pub fn lexical_prob(&self, src: &str, tgt: &str) -> f64 {
        self.probs
            .get(src)
            .and_then(|m| m.get(tgt))
            .copied()
            .unwrap_or(1e-7)
    }

    /// Computes Viterbi word alignments `(src_idx, tgt_idx)` excluding `<NULL>`.
    pub fn align_sentence(&self, src: &[String], tgt: &[String]) -> Vec<(usize, usize)> {
        let mut links = Vec::new();
        for (ti, tw) in tgt.iter().enumerate() {
            let mut best: Option<(usize, f64)> = None;
            let null_p = self.lexical_prob("<NULL>", tw);
            for (si, sw) in src.iter().enumerate() {
                let p = self.lexical_prob(sw, tw);
                if p > null_p && best.map(|(_, bp)| p > bp).unwrap_or(true) {
                    best = Some((si, p));
                }
            }
            if let Some((si, _)) = best {
                links.push((si, ti));
            }
        }
        links
    }
}

/// Symmetrizes forward (`src -> tgt`) and backward (`tgt -> src`) IBM-1 alignments
/// and extracts high-confidence bilingual lexicon entries.
pub fn extract_symmetrized_lexicon(
    pairs: &[(Vec<String>, Vec<String>)],
    iterations: usize,
    min_score: f64,
) -> Vec<LexiconEntry> {
    let fwd = IbmModel1::train(pairs, iterations);
    let rev_pairs: Vec<(Vec<String>, Vec<String>)> =
        pairs.iter().map(|(s, t)| (t.clone(), s.clone())).collect();
    let bwd = IbmModel1::train(&rev_pairs, iterations);

    let mut entries: BTreeMap<(String, String), LexiconEntry> = BTreeMap::new();
    for (sw, tgts) in &fwd.probs {
        if sw == "<NULL>" {
            continue;
        }
        for (tw, &fp) in tgts {
            let bp = bwd.lexical_prob(tw, sw);
            let denom = fp + bp;
            let harm = if denom > 0.0 { 2.0 * fp * bp / denom } else { 0.0 };
            if harm >= min_score {
                entries.insert(
                    (sw.clone(), tw.clone()),
                    LexiconEntry {
                        source_word: sw.clone(),
                        target_word: tw.clone(),
                        forward_prob: fp,
                        backward_prob: bp,
                        harmonic_score: harm,
                    },
                );
            }
        }
    }

    let mut out: Vec<LexiconEntry> = entries.into_values().collect();
    out.sort_by(|a, b| {
        b.harmonic_score
            .partial_cmp(&a.harmonic_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}
