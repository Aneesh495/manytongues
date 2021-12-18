//! Bounded LRU translation segment cache keyed by normalized source, pair, style, domain, and glossary digest.

use std::collections::{HashMap, VecDeque};

use manytongues_spec::TranslationResult;
use sha2::{Digest, Sha256};

/// Deterministic bounded-capacity segment cache accelerating repeated technical boilerplate.
pub struct SegmentTranslationCache {
    capacity: usize,
    entries: HashMap<String, TranslationResult>,
    order: VecDeque<String>,
    pub hits: usize,
    pub misses: usize,
}

impl SegmentTranslationCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            entries: HashMap::new(),
            order: VecDeque::new(),
            hits: 0,
            misses: 0,
        }
    }

    pub fn make_key(
        text: &str,
        src: &str,
        tgt: &str,
        style: &str,
        domain: &str,
        glossary_sig: &str,
    ) -> String {
        let mut h = Sha256::new();
        h.update(text.as_bytes());
        h.update(b"|");
        h.update(src.as_bytes());
        h.update(b"->");
        h.update(tgt.as_bytes());
        h.update(b"|");
        h.update(style.as_bytes());
        h.update(b"|");
        h.update(domain.as_bytes());
        h.update(b"|");
        h.update(glossary_sig.as_bytes());
        hex::encode(h.finalize())
    }

    pub fn get(&mut self, key: &str) -> Option<TranslationResult> {
        if let Some(val) = self.entries.get(key).cloned() {
            self.hits += 1;
            self.order.retain(|k| k != key);
            self.order.push_back(key.to_string());
            Some(val)
        } else {
            self.misses += 1;
            None
        }
    }

    pub fn insert(&mut self, key: String, val: TranslationResult) {
        if self.entries.contains_key(&key) {
            self.order.retain(|k| k != &key);
        } else if self.entries.len() >= self.capacity
            && let Some(oldest) = self.order.pop_front()
        {
            self.entries.remove(&oldest);
        }
        self.order.push_back(key.clone());
        self.entries.insert(key, val);
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
