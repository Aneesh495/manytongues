//! Per-client sliding-window token & request quota governor protecting CPU inference
//! workers from burst saturation while reporting remaining allowance cleanly.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateQuotaConfig {
    pub window_seconds: u64,
    pub max_requests_per_window: usize,
    pub max_bytes_per_window: usize,
}

impl Default for RateQuotaConfig {
    fn default() -> Self {
        Self {
            window_seconds: 60,
            max_requests_per_window: 120,
            max_bytes_per_window: 2 * 1024 * 1024,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct RateCheckVerdict {
    pub allowed: bool,
    pub remaining_requests: usize,
    pub remaining_bytes: usize,
    pub window_seconds: u64,
}

#[derive(Default)]
struct ClientBucket {
    events: VecDeque<(Instant, usize)>,
}

/// Thread-safe sliding-window rate & byte governor keyed by client tag (`ip` or API key).
#[derive(Clone)]
pub struct RatePolicyTracker {
    cfg: RateQuotaConfig,
    buckets: Arc<Mutex<HashMap<String, ClientBucket>>>,
}

impl RatePolicyTracker {
    pub fn new(cfg: RateQuotaConfig) -> Self {
        Self {
            cfg,
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn check_and_record(&self, client_key: &str, payload_bytes: usize) -> RateCheckVerdict {
        self.check_and_record_at(client_key, payload_bytes, Instant::now())
    }

    pub fn check_and_record_at(
        &self,
        client_key: &str,
        payload_bytes: usize,
        now: Instant,
    ) -> RateCheckVerdict {
        let cutoff = now
            .checked_sub(Duration::from_secs(self.cfg.window_seconds))
            .unwrap_or(now);
        let mut map = self.buckets.lock().unwrap();
        let bucket = map.entry(client_key.to_string()).or_default();

        while let Some(&(ts, _)) = bucket.events.front() {
            if ts < cutoff {
                bucket.events.pop_front();
            } else {
                break;
            }
        }

        let used_reqs = bucket.events.len();
        let used_bytes: usize = bucket.events.iter().map(|&(_, b)| b).sum();
        let req_ok = used_reqs < self.cfg.max_requests_per_window;
        let bytes_ok = used_bytes.saturating_add(payload_bytes) <= self.cfg.max_bytes_per_window;

        if req_ok && bytes_ok {
            bucket.events.push_back((now, payload_bytes));
            RateCheckVerdict {
                allowed: true,
                remaining_requests: self.cfg.max_requests_per_window - (used_reqs + 1),
                remaining_bytes: self.cfg.max_bytes_per_window - (used_bytes + payload_bytes),
                window_seconds: self.cfg.window_seconds,
            }
        } else {
            RateCheckVerdict {
                allowed: false,
                remaining_requests: self.cfg.max_requests_per_window.saturating_sub(used_reqs),
                remaining_bytes: self.cfg.max_bytes_per_window.saturating_sub(used_bytes),
                window_seconds: self.cfg.window_seconds,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_sliding_window_request_and_byte_limits() {
        let tracker = RatePolicyTracker::new(RateQuotaConfig {
            window_seconds: 60,
            max_requests_per_window: 2,
            max_bytes_per_window: 1000,
        });
        let t0 = Instant::now();
        assert!(tracker.check_and_record_at("c1", 400, t0).allowed);
        assert!(tracker.check_and_record_at("c1", 400, t0).allowed);
        assert!(!tracker.check_and_record_at("c1", 100, t0).allowed);

        // Advances past 60s window -> bucket clears cleanly
        let t1 = t0 + Duration::from_secs(61);
        assert!(tracker.check_and_record_at("c1", 400, t1).allowed);
    }
}
