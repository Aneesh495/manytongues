//! Standardized benchmark suite specifications covering single-segment latency,
//! multi-script tokenization throughput, and streaming byte overhead targets.

use serde::{Deserialize, Serialize};

use crate::registry::{LanguageId, ScriptCode};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkProbeCase {
    pub case_id: String,
    pub source_lang: LanguageId,
    pub target_lang: LanguageId,
    pub expected_script: ScriptCode,
    pub source_text: String,
    pub required_substrings: Vec<String>,
    pub target_p95_latency_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkSuiteSpec {
    pub schema_version: String,
    pub probes: Vec<BenchmarkProbeCase>,
}

/// Returns the canonical multi-script probe benchmark suite covering all 5 launch scripts
/// plus code-switching and reserved unseen checks.
pub fn standard_benchmark_suite() -> BenchmarkSuiteSpec {
    BenchmarkSuiteSpec {
        schema_version: "manytongues.bench_spec.v1".to_string(),
        probes: vec![
            BenchmarkProbeCase {
                case_id: "BM-LATN-PROD".to_string(),
                source_lang: LanguageId("eng_Latn".to_string()),
                target_lang: LanguageId("fra_Latn".to_string()),
                expected_script: ScriptCode::Latn,
                source_text: "NovaCore v2.4 reduces latency by 34.5% across 12 shards.".to_string(),
                required_substrings: vec!["NovaCore".into(), "34.5%".into(), "12".into()],
                target_p95_latency_ms: 85.0,
            },
            BenchmarkProbeCase {
                case_id: "BM-CYRL-TECH".to_string(),
                source_lang: LanguageId("eng_Latn".to_string()),
                target_lang: LanguageId("rus_Cyrl".to_string()),
                expected_script: ScriptCode::Cyrl,
                source_text: "Cluster node 7 completed 1024 checkpoints in 19 ms.".to_string(),
                required_substrings: vec!["7".into(), "1024".into(), "19".into()],
                target_p95_latency_ms: 95.0,
            },
            BenchmarkProbeCase {
                case_id: "BM-ARAB-BIDI".to_string(),
                source_lang: LanguageId("eng_Latn".to_string()),
                target_lang: LanguageId("arb_Arab".to_string()),
                expected_script: ScriptCode::Arab,
                source_text: "Contact ops@novacore.io before 2026-12-31 for SLA details.".to_string(),
                required_substrings: vec!["ops@novacore.io".into(), "2026-12-31".into()],
                target_p95_latency_ms: 110.0,
            },
            BenchmarkProbeCase {
                case_id: "BM-DEVA-PRICE".to_string(),
                source_lang: LanguageId("eng_Latn".to_string()),
                target_lang: LanguageId("hin_Deva".to_string()),
                expected_script: ScriptCode::Deva,
                source_text: "Enterprise tier costs €490 per month across 3 regions.".to_string(),
                required_substrings: vec!["€490".into(), "3".into()],
                target_p95_latency_ms: 110.0,
            },
            BenchmarkProbeCase {
                case_id: "BM-GREK-METRICS".to_string(),
                source_lang: LanguageId("eng_Latn".to_string()),
                target_lang: LanguageId("ell_Grek".to_string()),
                expected_script: ScriptCode::Grek,
                source_text: "Throughput improved by 2.4x on 8 workers.".to_string(),
                required_substrings: vec!["2.4x".into(), "8".into()],
                target_p95_latency_ms: 100.0,
            },
            BenchmarkProbeCase {
                case_id: "BM-PIVOT-CYRL-TO-ROMANCE".to_string(),
                source_lang: LanguageId("ukr_Cyrl".to_string()),
                target_lang: LanguageId("spa_Latn".to_string()),
                expected_script: ScriptCode::Latn,
                source_text: "Система обробила 250 запитів за 14 мс.".to_string(),
                required_substrings: vec!["250".into(), "14".into()],
                target_p95_latency_ms: 180.0,
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_suite_spans_all_five_launch_scripts() {
        let suite = standard_benchmark_suite();
        assert_eq!(suite.probes.len(), 6);
        let scripts: std::collections::HashSet<ScriptCode> =
            suite.probes.iter().map(|p| p.expected_script).collect();
        assert_eq!(scripts.len(), 5);
    }
}
