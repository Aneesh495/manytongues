//! Bounded LRU cache of Transformer `EncoderState` activations keyed by canonical
//! `(model_sha256, conditioned_src_tokens)` hash for multi-target & direct-vs-pivot reuse.

use std::collections::{HashMap, VecDeque};

use sha2::{Digest, Sha256};

use crate::weights::EncoderState;

/// Bounded FIFO/LRU cache preventing redundant Transformer encoder passes on repeated sources.
#[derive(Debug, Clone)]
pub struct EncoderStateCache {
    capacity: usize,
    order: VecDeque<String>,
    states: HashMap<String, EncoderState>,
    pub hits: usize,
    pub misses: usize,
}

impl EncoderStateCache {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(4),
            order: VecDeque::new(),
            states: HashMap::new(),
            hits: 0,
            misses: 0,
        }
    }

    pub fn cache_key(model_sha256: &str, src_ids: &[u32]) -> String {
        let mut h = Sha256::new();
        h.update(model_sha256.as_bytes());
        h.update(b":");
        for &id in src_ids {
            h.update(id.to_le_bytes());
        }
        hex::encode(h.finalize())
    }

    pub fn get(&mut self, key: &str) -> Option<&EncoderState> {
        if self.states.contains_key(key) {
            self.hits += 1;
            self.states.get(key)
        } else {
            self.misses += 1;
            None
        }
    }

    pub fn insert(&mut self, key: String, state: EncoderState) {
        if self.states.contains_key(&key) {
            self.states.insert(key, state);
            return;
        }
        while self.order.len() >= self.capacity {
            if let Some(evicted) = self.order.pop_front() {
                self.states.remove(&evicted);
            }
        }
        self.order.push_back(key.clone());
        self.states.insert(key, state);
    }

    pub fn len(&self) -> usize {
        self.states.len()
    }

    pub fn is_empty(&self) -> bool {
        self.states.is_empty()
    }

    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            0.0
        } else {
            self.hits as f64 / total as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encoder_cache_evicts_and_tracks_hit_rate() {
        let mut cache = EncoderStateCache::new(4);
        let dummy = EncoderState {
            seq_len: 3,
            hidden: vec![0.1; 12],
            cross_kv: vec![],
        };
        for i in 0..6u32 {
            let k = EncoderStateCache::cache_key("sha1", &[1, 2, i]);
            assert!(cache.get(&k).is_none());
            cache.insert(k, dummy.clone());
        }
        assert_eq!(cache.len(), 4);
        let recent_k = EncoderStateCache::cache_key("sha1", &[1, 2, 5]);
        assert!(cache.get(&recent_k).is_some());
        assert!(cache.hit_rate() > 0.0);
    }
}
