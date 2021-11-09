//! Runtime request telemetry collector tracking pair counts, status counts, and latency buckets.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use manytongues_spec::RouteStatus;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TelemetrySnapshot {
    pub total_requests: usize,
    pub total_errors: usize,
    pub by_pair: BTreeMap<String, usize>,
    pub by_status: BTreeMap<String, usize>,
    pub mean_latency_ms: f64,
    pub p95_latency_ms: f64,
}

#[derive(Clone, Default)]
pub struct ServerTelemetry {
    inner: Arc<Mutex<TelemetryState>>,
}

#[derive(Default)]
struct TelemetryState {
    total_requests: usize,
    total_errors: usize,
    by_pair: BTreeMap<String, usize>,
    by_status: BTreeMap<String, usize>,
    latencies_ms: Vec<f64>,
}

impl ServerTelemetry {
    pub fn record_success(&self, src: &str, tgt: &str, status: RouteStatus, latency_ms: f64) {
        let mut st = self.inner.lock().unwrap();
        st.total_requests += 1;
        *st.by_pair.entry(format!("{src}->{tgt}")).or_insert(0) += 1;
        *st.by_status.entry(format!("{status:?}")).or_insert(0) += 1;
        if st.latencies_ms.len() >= 2048 {
            st.latencies_ms.remove(0);
        }
        st.latencies_ms.push(latency_ms);
    }

    pub fn record_error(&self) {
        let mut st = self.inner.lock().unwrap();
        st.total_requests += 1;
        st.total_errors += 1;
    }

    pub fn snapshot(&self) -> TelemetrySnapshot {
        let st = self.inner.lock().unwrap();
        let mean_ms = if st.latencies_ms.is_empty() {
            0.0
        } else {
            st.latencies_ms.iter().sum::<f64>() / st.latencies_ms.len() as f64
        };
        let mut sorted = st.latencies_ms.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let p95 = if sorted.is_empty() {
            0.0
        } else {
            let idx = (((sorted.len() as f64) - 1.0) * 0.95).round() as usize;
            sorted[idx.min(sorted.len() - 1)]
        };

        TelemetrySnapshot {
            total_requests: st.total_requests,
            total_errors: st.total_errors,
            by_pair: st.by_pair.clone(),
            by_status: st.by_status.clone(),
            mean_latency_ms: mean_ms,
            p95_latency_ms: p95,
        }
    }
}
