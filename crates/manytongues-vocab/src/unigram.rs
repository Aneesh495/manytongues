//! SentencePiece-compatible Unigram Language Model subword trainer and Viterbi tokenizer.

use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};

use manytongues_spec::{
    DomainHint, ErrorCode, LanguageId, LanguageRegistry, ManyTonguesError, Result, ScriptCode,
    SpanKind, StyleHint,
};
use manytongues_unicode::{normalize_for_script, segment_code_switch};
use serde::{Deserialize, Serialize};

use crate::specials::{ControlTokenSet, SpecialIds, SPIECE_UNDERLINE};

/// Hyperparameters for Unigram vocabulary training.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainerConfig {
    pub vocab_size: usize,
    pub seed_multiplier: usize,
    pub max_piece_chars: usize,
    pub em_iterations: usize,
    pub shrink_factor: f64,
    pub min_piece_count: usize,
}

impl Default for TrainerConfig {
    fn default() -> Self {
        Self {
            vocab_size: 16_384,
            seed_multiplier: 4,
            max_piece_chars: 16,
            em_iterations: 4,
            shrink_factor: 0.78,
            min_piece_count: 2,
        }
    }
}

/// Single subword entry in a Unigram vocabulary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnigramPiece {
    pub piece: String,
    pub log_prob: f64,
    pub is_control: bool,
}

/// Trained Unigram vocabulary supporting Viterbi encoding, byte fallback, and safe UTF-8 decoding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnigramVocab {
    pub schema_version: String,
    pub vocab_size: usize,
    pub special_ids: SpecialIds,
    pub pieces: Vec<UnigramPiece>,
    #[serde(skip)]
    piece_to_id: HashMap<String, u32>,
    #[serde(skip)]
    max_piece_bytes: usize,
}

impl UnigramVocab {
    /// Rebuilds fast lookup indexes after deserialization.
    pub fn rebuild_index(&mut self) {
        self.piece_to_id.clear();
        self.max_piece_bytes = 1;
        for (idx, p) in self.pieces.iter().enumerate() {
            self.piece_to_id.insert(p.piece.clone(), idx as u32);
            if !p.is_control && p.piece.len() > self.max_piece_bytes {
                self.max_piece_bytes = p.piece.len();
            }
        }
        self.vocab_size = self.pieces.len();
    }

    pub fn token_to_id(&self, token: &str) -> Option<u32> {
        self.piece_to_id.get(token).copied()
    }

    pub fn id_to_token(&self, id: u32) -> Option<&str> {
        self.pieces.get(id as usize).map(|p| p.piece.as_str())
    }

    pub fn is_control_id(&self, id: u32) -> bool {
        self.pieces
            .get(id as usize)
            .map(|p| p.is_control)
            .unwrap_or(false)
    }

    /// Trains a balanced multilingual Unigram vocabulary using EM + loss-based pruning.
    pub fn train_from_sentences(
        sentences: &[(String, ScriptCode)],
        registry: &LanguageRegistry,
        config: &TrainerConfig,
    ) -> Result<Self> {
        if sentences.is_empty() {
            return Err(ManyTonguesError::new(
                ErrorCode::EmptyInput,
                "Cannot train subword vocabulary from an empty corpus",
            ));
        }

        let controls = ControlTokenSet::from_registry(registry);
        if config.vocab_size <= controls.ordered_tokens.len() + 64 {
            return Err(ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                format!(
                    "vocab_size {} must exceed control token count ({}) + 64",
                    config.vocab_size,
                    controls.ordered_tokens.len()
                ),
            ));
        }

        // Normalize and prepend sentencepiece underline on word starts
        let mut word_counts: HashMap<String, usize> = HashMap::new();
        let mut char_counts: HashMap<char, usize> = HashMap::new();

        for (raw, script) in sentences {
            let norm = normalize_for_script(raw, *script);
            for word in norm.split_whitespace() {
                if word.is_empty() {
                    continue;
                }
                let sp_word = format!("{SPIECE_UNDERLINE}{word}");
                *word_counts.entry(sp_word).or_insert(0) += 1;
                for ch in word.chars() {
                    *char_counts.entry(ch).or_insert(0) += 1;
                }
            }
        }
        *char_counts.entry(SPIECE_UNDERLINE).or_insert(0) += sentences.len().max(1);

        // Harvest candidate substrings up to max_piece_chars
        let mut substr_counts: HashMap<String, usize> = HashMap::new();
        for (word, &freq) in &word_counts {
            let chars: Vec<char> = word.chars().collect();
            for start in 0..chars.len() {
                let limit = (start + config.max_piece_chars).min(chars.len());
                let mut buf = String::new();
                for &ch in &chars[start..limit] {
                    buf.push(ch);
                    // Only allow SPIECE_UNDERLINE at position 0 of a piece
                    if buf.chars().count() > 1 && ch == SPIECE_UNDERLINE {
                        break;
                    }
                    *substr_counts.entry(buf.clone()).or_insert(0) += freq;
                }
            }
        }

        let target_subwords = config.vocab_size - controls.ordered_tokens.len();
        let seed_cap = (target_subwords * config.seed_multiplier).max(target_subwords + 256);

        // Keep all single characters + top multi-char substrings by frequency * length
        let mut required_chars: BTreeMap<String, usize> = BTreeMap::new();
        for (ch, cnt) in &char_counts {
            required_chars.insert(ch.to_string(), *cnt);
        }

        let mut candidates: Vec<(String, usize, f64)> = substr_counts
            .into_iter()
            .filter(|(s, cnt)| {
                !controls.token_to_id.contains_key(s)
                    && (s.chars().count() == 1 || *cnt >= config.min_piece_count)
            })
            .map(|(s, cnt)| {
                let score = (cnt as f64) * (s.chars().count() as f64).powf(0.85);
                (s, cnt, score)
            })
            .collect();

        candidates.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(Ordering::Equal));

        let mut active_map: HashMap<String, f64> = HashMap::new();
        for (s, cnt) in required_chars {
            if !controls.token_to_id.contains_key(&s) {
                active_map.insert(s, cnt as f64);
            }
        }
        for (s, cnt, _) in candidates.into_iter().take(seed_cap) {
            active_map.entry(s).or_insert(cnt as f64);
        }

        // Convert counts to initial log probabilities
        normalize_log_probs(&mut active_map);

        // Top words slice for fast EM pruning
        let mut weighted_words: Vec<(String, usize)> = word_counts.into_iter().collect();
        weighted_words.sort_by(|a, b| b.1.cmp(&a.1));
        if weighted_words.len() > 25_000 {
            weighted_words.truncate(25_000);
        }

        // Iterative EM + loss-based pruning
        for _iter in 0..config.em_iterations {
            let mut expected_counts: HashMap<String, f64> = HashMap::new();
            for (word, freq) in &weighted_words {
                let seg = viterbi_segment_word(word, &active_map);
                for piece in seg {
                    *expected_counts.entry(piece).or_insert(0.0) += *freq as f64;
                }
            }

            // Update log probs with Laplace smoothing
            let total_mass: f64 = expected_counts.values().sum::<f64>() + active_map.len() as f64 * 0.1;
            for (piece, lp) in active_map.iter_mut() {
                let c = expected_counts.get(piece).copied().unwrap_or(0.0) + 0.1;
                *lp = (c / total_mass).ln();
            }

            if active_map.len() <= target_subwords {
                break;
            }

            let desired = ((active_map.len() as f64) * config.shrink_factor)
                .ceil()
                .max(target_subwords as f64) as usize;

            // Compute pruning loss: frequency * log-prob gap vs splitting piece further
            let mut prunable: Vec<(String, f64)> = active_map
                .iter()
                .filter(|(p, _)| p.chars().count() > 1)
                .map(|(p, &lp)| {
                    let freq = expected_counts.get(p).copied().unwrap_or(0.01);
                    let len_bonus = (p.chars().count() as f64).ln_1p();
                    let loss = freq * (-lp).recip().max(0.01) * len_bonus;
                    (p.clone(), loss)
                })
                .collect();

            prunable.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal));
            let to_remove = active_map.len().saturating_sub(desired);
            for (piece, _) in prunable.into_iter().take(to_remove) {
                active_map.remove(&piece);
            }
            normalize_log_probs(&mut active_map);
        }

        // Final trim if still slightly above target_subwords
        if active_map.len() > target_subwords {
            let mut ranked: Vec<(String, f64)> = active_map
                .iter()
                .filter(|(p, _)| p.chars().count() > 1)
                .map(|(p, &lp)| (p.clone(), lp))
                .collect();
            ranked.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(Ordering::Equal));
            let excess = active_map.len() - target_subwords;
            for (p, _) in ranked.into_iter().take(excess) {
                active_map.remove(&p);
            }
            normalize_log_probs(&mut active_map);
        }

        let mut pieces = Vec::with_capacity(controls.ordered_tokens.len() + active_map.len());
        for tok in &controls.ordered_tokens {
            pieces.push(UnigramPiece {
                piece: tok.clone(),
                log_prob: 0.0,
                is_control: true,
            });
        }

        let mut sorted_subwords: Vec<(String, f64)> = active_map.into_iter().collect();
        sorted_subwords.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(Ordering::Equal).then_with(|| a.0.cmp(&b.0)));

        for (piece, log_prob) in sorted_subwords {
            pieces.push(UnigramPiece {
                piece,
                log_prob,
                is_control: false,
            });
        }

        let mut vocab = Self {
            schema_version: crate::serialize::VOCAB_SCHEMA_VERSION.to_string(),
            vocab_size: pieces.len(),
            special_ids: controls.special_ids,
            pieces,
            piece_to_id: HashMap::new(),
            max_piece_bytes: 1,
        };
        vocab.rebuild_index();
        Ok(vocab)
    }

    /// Encodes normalized or raw text into subword IDs via Viterbi with byte fallback.
    pub fn encode(&self, text: &str, script: ScriptCode) -> Vec<u32> {
        let norm = normalize_for_script(text, script);
        if norm.is_empty() {
            return Vec::new();
        }
        let mut ids = Vec::new();
        for (idx, word) in norm.split_whitespace().enumerate() {
            let _ = idx;
            // Preserve exact placeholder or control tokens if they appear inline
            if let Some(ctrl_id) = self.piece_to_id.get(word)
                && self.is_control_id(*ctrl_id)
            {
                ids.push(*ctrl_id);
                continue;
            }
            let sp_word = format!("{SPIECE_UNDERLINE}{word}");
            self.encode_word_viterbi(&sp_word, &mut ids);
        }
        ids
    }

    /// Encodes a full conditioned encoder sequence with language, script, style, domain, and code-switch markers.
    pub fn encode_conditioned(
        &self,
        text: &str,
        src_lang: &LanguageId,
        tgt_lang: &LanguageId,
        style: StyleHint,
        domain: DomainHint,
        protected_brands: &[String],
    ) -> Vec<u32> {
        let mut ids = Vec::with_capacity(64);
        self.push_control_or_unk(&format!("<lang:{src_lang}>"), &mut ids);
        self.push_control_or_unk(&format!("<lang:{tgt_lang}>"), &mut ids);
        self.push_control_or_unk(&format!("<script:{}>", tgt_lang.script().as_str()), &mut ids);
        self.push_control_or_unk(style.control_token(), &mut ids);
        self.push_control_or_unk(domain.control_token(), &mut ids);

        let spans = segment_code_switch(text, src_lang.script(), protected_brands);
        for span in spans {
            let chunk = span.text.trim();
            if chunk.is_empty() {
                continue;
            }
            if span.kind == SpanKind::CodeSwitchForeign {
                ids.push(self.special_ids.cs_start_id);
                ids.extend(self.encode(chunk, span.script));
                ids.push(self.special_ids.cs_end_id);
            } else {
                ids.extend(self.encode(chunk, src_lang.script()));
            }
        }
        ids.push(self.special_ids.eos_id);
        ids
    }

    fn push_control_or_unk(&self, tok: &str, out: &mut Vec<u32>) {
        if let Some(&id) = self.piece_to_id.get(tok) {
            out.push(id);
        }
    }

    fn encode_word_viterbi(&self, word: &str, out: &mut Vec<u32>) {
        let n = word.len();
        if n == 0 {
            return;
        }
        let mut best_score = vec![f64::NEG_INFINITY; n + 1];
        let mut back_ptr: Vec<Option<(usize, u32)>> = vec![None; n + 1];
        best_score[0] = 0.0;

        for start in 0..n {
            if !word.is_char_boundary(start) || best_score[start] == f64::NEG_INFINITY {
                continue;
            }
            let max_end = (start + self.max_piece_bytes).min(n);
            let mut matched_char = false;

            for end in (start + 1)..=max_end {
                if !word.is_char_boundary(end) {
                    continue;
                }
                let sub = &word[start..end];
                if let Some(&id) = self.piece_to_id.get(sub) {
                    let piece = &self.pieces[id as usize];
                    if !piece.is_control {
                        matched_char = true;
                        let cand = best_score[start] + piece.log_prob;
                        if cand > best_score[end] {
                            best_score[end] = cand;
                            back_ptr[end] = Some((start, id));
                        }
                    }
                }
            }

            // Guarantee progress using UTF-8 byte fallback tokens if character is out-of-vocab
            if !matched_char {
                let ch = word[start..].chars().next().unwrap();
                let ch_len = ch.len_utf8();
                let end = start + ch_len;
                let mut byte_ids = Vec::with_capacity(ch_len);
                for &b in &word.as_bytes()[start..end] {
                    let btok = ControlTokenSet::byte_token(b);
                    let id = self
                        .piece_to_id
                        .get(&btok)
                        .copied()
                        .unwrap_or(self.special_ids.unk_id);
                    byte_ids.push(id);
                }
                let penalty = -22.0 * (ch_len as f64);
                let cand = best_score[start] + penalty;
                if cand > best_score[end] {
                    best_score[end] = cand;
                    // Encode first byte link; fallback path reconstructs bytes cleanly
                    back_ptr[end] = Some((start, byte_ids[0]));
                }
            }
        }

        // Backtrack token IDs (re-expanding multi-byte fallback characters)
        let mut segments: Vec<(usize, usize, u32)> = Vec::new();
        let mut cur = n;
        while cur > 0 {
            if let Some((prev, id)) = back_ptr[cur] {
                segments.push((prev, cur, id));
                cur = prev;
            } else {
                break;
            }
        }
        segments.reverse();

        for (start, end, id) in segments {
            let tok = &self.pieces[id as usize].piece;
            if ControlTokenSet::parse_byte_token(tok).is_some() && end - start > 1 {
                for &b in &word.as_bytes()[start..end] {
                    let btok = ControlTokenSet::byte_token(b);
                    out.push(
                        self.piece_to_id
                            .get(&btok)
                            .copied()
                            .unwrap_or(self.special_ids.unk_id),
                    );
                }
            } else {
                out.push(id);
            }
        }
    }

    /// Decodes token IDs back into clean UTF-8 text, safely buffering byte-fallback runs
    /// and stripping structural control symbols.
    pub fn decode(&self, ids: &[u32]) -> String {
        let mut raw_bytes: Vec<u8> = Vec::with_capacity(ids.len() * 4);
        for &id in ids {
            let Some(p) = self.pieces.get(id as usize) else {
                continue;
            };
            if let Some(b) = ControlTokenSet::parse_byte_token(&p.piece) {
                raw_bytes.push(b);
                continue;
            }
            if p.is_control {
                if p.piece.starts_with('⟦') {
                    if !raw_bytes.is_empty() && !raw_bytes.ends_with(b" ") {
                        raw_bytes.push(b' ');
                    }
                    raw_bytes.extend_from_slice(p.piece.as_bytes());
                }
                continue;
            }
            raw_bytes.extend_from_slice(p.piece.as_bytes());
        }

        let text = String::from_utf8_lossy(&raw_bytes);
        text.replace(SPIECE_UNDERLINE, " ").trim().to_string()
    }
}

fn normalize_log_probs(counts: &mut HashMap<String, f64>) {
    let total: f64 = counts.values().sum::<f64>().max(1.0);
    for val in counts.values_mut() {
        *val = ((*val).max(0.5) / total).ln();
    }
}

fn viterbi_segment_word(word: &str, log_probs: &HashMap<String, f64>) -> Vec<String> {
    let n = word.len();
    let mut best = vec![f64::NEG_INFINITY; n + 1];
    let mut back: Vec<Option<usize>> = vec![None; n + 1];
    best[0] = 0.0;

    for start in 0..n {
        if !word.is_char_boundary(start) || best[start] == f64::NEG_INFINITY {
            continue;
        }
        for end in (start + 1)..=n {
            if !word.is_char_boundary(end) {
                continue;
            }
            let sub = &word[start..end];
            if let Some(&lp) = log_probs.get(sub) {
                let cand = best[start] + lp;
                if cand > best[end] {
                    best[end] = cand;
                    back[end] = Some(start);
                }
            } else if sub.chars().count() == 1 {
                let cand = best[start] - 20.0;
                if cand > best[end] {
                    best[end] = cand;
                    back[end] = Some(start);
                }
            }
        }
    }

    let mut out = Vec::new();
    let mut cur = n;
    while cur > 0 {
        if let Some(prev) = back[cur] {
            out.push(word[prev..cur].to_string());
            cur = prev;
        } else {
            break;
        }
    }
    out.reverse();
    out
}
