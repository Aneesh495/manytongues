//! Symmetrized word alignment (`grow-diag-final-and`) and consistent bilingual
//! phrase extraction with forward/backward translation probabilities.

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::ibm1::IbmModel1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhraseEntry {
    pub source_phrase: String,
    pub target_phrase: String,
    pub count: usize,
    pub p_tgt_given_src: f64,
    pub p_src_given_tgt: f64,
    pub lexical_weight: f64,
}

/// Computes `grow-diag-final-and` symmetrized alignment links from forward and backward Viterbi links.
pub fn symmetrize_alignments(
    src_len: usize,
    tgt_len: usize,
    fwd_links: &[(usize, usize)], // (s, t)
    bwd_links: &[(usize, usize)], // (t, s)
) -> Vec<(usize, usize)> {
    let fwd: HashSet<(usize, usize)> = fwd_links.iter().copied().collect();
    let bwd_as_st: HashSet<(usize, usize)> = bwd_links.iter().map(|&(t, s)| (s, t)).collect();

    let union: HashSet<(usize, usize)> = fwd.union(&bwd_as_st).copied().collect();
    let mut aligned: HashSet<(usize, usize)> = fwd.intersection(&bwd_as_st).copied().collect();

    let mut src_used = vec![false; src_len];
    let mut tgt_used = vec![false; tgt_len];
    for &(s, t) in &aligned {
        if s < src_len && t < tgt_len {
            src_used[s] = true;
            tgt_used[t] = true;
        }
    }

    // Grow-diag: iteratively add neighboring points in union where at least one side is unaligned
    let neighbors: [(isize, isize); 8] = [
        (-1, 0), (0, -1), (1, 0), (0, 1),
        (-1, -1), (-1, 1), (1, -1), (1, 1),
    ];

    loop {
        let mut added = false;
        let snapshot: Vec<(usize, usize)> = aligned.iter().copied().collect();
        for (s, t) in snapshot {
            for (ds, dt) in neighbors {
                let ns = s as isize + ds;
                let nt = t as isize + dt;
                if ns < 0 || nt < 0 || ns >= src_len as isize || nt >= tgt_len as isize {
                    continue;
                }
                let cand = (ns as usize, nt as usize);
                if !aligned.contains(&cand)
                    && union.contains(&cand)
                    && (!src_used[cand.0] || !tgt_used[cand.1])
                {
                    aligned.insert(cand);
                    src_used[cand.0] = true;
                    tgt_used[cand.1] = true;
                    added = true;
                }
            }
        }
        if !added {
            break;
        }
    }

    // Final-and: attach unaligned points present in both or either alignment without creating overlaps
    for &(s, t) in &union {
        if s < src_len && t < tgt_len && !src_used[s] && !tgt_used[t] {
            aligned.insert((s, t));
            src_used[s] = true;
            tgt_used[t] = true;
        }
    }

    let mut out: Vec<(usize, usize)> = aligned.into_iter().collect();
    out.sort_unstable();
    out
}

/// Extracts consistent bilingual phrases up to `max_phrase_len` from tokenized sentence pairs.
pub fn extract_phrase_table(
    pairs: &[(Vec<String>, Vec<String>)],
    max_phrase_len: usize,
    ibm_iters: usize,
    min_count: usize,
) -> Vec<PhraseEntry> {
    let fwd = IbmModel1::train(pairs, ibm_iters);
    let rev_pairs: Vec<(Vec<String>, Vec<String>)> =
        pairs.iter().map(|(s, t)| (t.clone(), s.clone())).collect();
    let bwd = IbmModel1::train(&rev_pairs, ibm_iters);

    let mut pair_counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut src_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut tgt_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut lex_scores: BTreeMap<(String, String), f64> = BTreeMap::new();

    for (src, tgt) in pairs {
        let fl = fwd.align_sentence(src, tgt);
        let bl = bwd.align_sentence(tgt, src);
        let sym = symmetrize_alignments(src.len(), tgt.len(), &fl, &bl);
        if sym.is_empty() {
            continue;
        }

        for s_start in 0..src.len() {
            for s_end in s_start..(s_start + max_phrase_len).min(src.len()) {
                let mut t_min = usize::MAX;
                let mut t_max = 0usize;
                for &(si, ti) in &sym {
                    if si >= s_start && si <= s_end {
                        t_min = t_min.min(ti);
                        t_max = t_max.max(ti);
                    }
                }
                if t_min == usize::MAX || (t_max - t_min + 1) > max_phrase_len {
                    continue;
                }
                // Consistency check: no point inside [t_min..=t_max] maps outside [s_start..=s_end]
                let consistent = sym
                    .iter()
                    .all(|&(si, ti)| !(ti >= t_min && ti <= t_max && (si < s_start || si > s_end)));
                if !consistent {
                    continue;
                }

                let sp = src[s_start..=s_end].join(" ");
                let tp = tgt[t_min..=t_max].join(" ");
                *pair_counts.entry((sp.clone(), tp.clone())).or_insert(0) += 1;
                *src_counts.entry(sp.clone()).or_insert(0) += 1;
                *tgt_counts.entry(tp.clone()).or_insert(0) += 1;

                let mut lex_prod = 1.0f64;
                for tw in &tgt[t_min..=t_max] {
                    let mut best_p = fwd.lexical_prob("<NULL>", tw);
                    for sw in &src[s_start..=s_end] {
                        best_p = best_p.max(fwd.lexical_prob(sw, tw));
                    }
                    lex_prod *= best_p;
                }
                lex_scores.entry((sp, tp)).or_insert(lex_prod);
            }
        }
    }

    let mut entries = Vec::new();
    for ((sp, tp), cnt) in pair_counts {
        if cnt < min_count {
            continue;
        }
        let sc = src_counts.get(&sp).copied().unwrap_or(cnt) as f64;
        let tc = tgt_counts.get(&tp).copied().unwrap_or(cnt) as f64;
        let lw = lex_scores.get(&(sp.clone(), tp.clone())).copied().unwrap_or(0.01);
        entries.push(PhraseEntry {
            source_phrase: sp,
            target_phrase: tp,
            count: cnt,
            p_tgt_given_src: cnt as f64 / sc.max(1.0),
            p_src_given_tgt: cnt as f64 / tc.max(1.0),
            lexical_weight: lw,
        });
    }

    entries.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.source_phrase.cmp(&b.source_phrase)));
    entries
}
