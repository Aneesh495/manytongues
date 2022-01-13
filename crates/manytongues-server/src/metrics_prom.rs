//! OpenMetrics / Prometheus text format exposition for runtime health, request
//! counts, route validation breakdown, latency quantiles, and TM index size.

use serde::{Deserialize, Serialize};

use crate::telemetry::TelemetrySnapshot;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeMetricsSummary {
    pub requests_total: usize,
    pub errors_total: usize,
    pub mean_latency_ms: f64,
    pub p95_latency_ms: f64,
    pub vocab_size: usize,
    pub tm_entries: usize,
}

/// Renders Prometheus / OpenMetrics v0.0.4 exposition text from server telemetry.
pub fn render_prometheus_metrics(
    snap: &TelemetrySnapshot,
    model_id: &str,
    vocab_size: usize,
    tm_entries: usize,
) -> String {
    let mut out = String::with_capacity(1024);
    out.push_str("# HELP manytongues_requests_total Total translation API requests served.\n");
    out.push_str("# TYPE manytongues_requests_total counter\n");
    out.push_str(&format!(
        "manytongues_requests_total{{model=\"{}\"}} {}\n",
        escape_prom(model_id),
        snap.total_requests
    ));

    out.push_str("# HELP manytongues_errors_total Total failed translation API requests.\n");
    out.push_str("# TYPE manytongues_errors_total counter\n");
    out.push_str(&format!(
        "manytongues_errors_total{{model=\"{}\"}} {}\n",
        escape_prom(model_id),
        snap.total_errors
    ));

    out.push_str("# HELP manytongues_latency_mean_ms Mean translation request latency in milliseconds.\n");
    out.push_str("# TYPE manytongues_latency_mean_ms gauge\n");
    out.push_str(&format!(
        "manytongues_latency_mean_ms {:.3}\n",
        snap.mean_latency_ms
    ));

    out.push_str("# HELP manytongues_latency_p95_ms 95th percentile translation latency in milliseconds.\n");
    out.push_str("# TYPE manytongues_latency_p95_ms gauge\n");
    out.push_str(&format!(
        "manytongues_latency_p95_ms {:.3}\n",
        snap.p95_latency_ms
    ));

    out.push_str("# HELP manytongues_vocab_size Loaded subword vocabulary size.\n");
    out.push_str("# TYPE manytongues_vocab_size gauge\n");
    out.push_str(&format!("manytongues_vocab_size {vocab_size}\n"));

    out.push_str("# HELP manytongues_tm_entries Loaded translation memory segments.\n");
    out.push_str("# TYPE manytongues_tm_entries gauge\n");
    out.push_str(&format!("manytongues_tm_entries {tm_entries}\n"));

    if !snap.by_status.is_empty() {
        out.push_str("# HELP manytongues_route_status_total Requests grouped by validation route status.\n");
        out.push_str("# TYPE manytongues_route_status_total counter\n");
        for (status, count) in &snap.by_status {
            out.push_str(&format!(
                "manytongues_route_status_total{{status=\"{}\"}} {count}\n",
                escape_prom(status)
            ));
        }
    }

    if !snap.by_pair.is_empty() {
        out.push_str("# HELP manytongues_pair_requests_total Requests grouped by language direction.\n");
        out.push_str("# TYPE manytongues_pair_requests_total counter\n");
        for (pair, count) in &snap.by_pair {
            out.push_str(&format!(
                "manytongues_pair_requests_total{{pair=\"{}\"}} {count}\n",
                escape_prom(pair)
            ));
        }
    }

    out
}

fn escape_prom(val: &str) -> String {
    val.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn renders_valid_openmetrics_exposition() {
        let mut by_status = BTreeMap::new();
        by_status.insert("ValidatedDirect".to_string(), 7);
        let mut by_pair = BTreeMap::new();
        by_pair.insert("eng_Latn->fra_Latn".to_string(), 7);
        let snap = TelemetrySnapshot {
            total_requests: 8,
            total_errors: 1,
            by_pair,
            by_status,
            mean_latency_ms: 14.25,
            p95_latency_ms: 28.5,
        };
        let body = render_prometheus_metrics(&snap, "seed17", 8192, 40000);
        assert!(body.contains("manytongues_requests_total{model=\"seed17\"} 8"));
        assert!(body.contains("manytongues_route_status_total{status=\"ValidatedDirect\"} 7"));
        assert!(body.contains("manytongues_vocab_size 8192"));
    }
}
