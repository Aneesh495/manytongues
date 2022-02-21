//! Corpus ingestion, rights-cleared license verification, document and near-duplicate
//! deduplication, sentence alignment, language-balanced partitioning, and split freezing.

pub mod align;
pub mod audit;
pub mod backtranslation_sim;
pub mod balanced_sampler;
pub mod bt_filter;
pub mod corpus_stats;
pub mod curriculum;
pub mod dedup;
pub mod domain_classifier;
pub mod io;
pub mod license;
pub mod license_audit;
pub mod markdown_doc;
pub mod opus_formats;
pub mod parallel_validator;
pub mod partition;
pub mod quality_filter;
pub mod sgml_flores;
pub mod sharded_writer;
pub mod srt_vtt;
pub mod synth_cs;
pub mod synth_probes;
pub mod tmx_xliff;

pub use align::{align_documents, filter_parallel_pair, AlignmentConfig, PairFilterOutcome};
pub use audit::{audit_corpus_balance, CorpusAuditReport};
pub use backtranslation_sim::{
    filter_bt_batch, score_bt_roundtrip, BtCycleBatchSummary, BtCycleScore,
};
pub use balanced_sampler::{
    compute_temperature_pair_weights, rebalance_parallel_records, PairSamplingAllocation,
    RebalancePlanReport,
};
pub use bt_filter::{validate_back_translation, BackTranslationConfig, BackTranslationVerdict};
pub use corpus_stats::{compute_corpus_stats, CorpusStatsReport};
pub use curriculum::{difficulty_score, sort_by_curriculum};
pub use dedup::{simhash64, verify_no_split_leakage, Deduplicator, DedupStats};
pub use domain_classifier::{classify_domain, DomainClassification};
pub use io::{read_moses_sharded, read_parallel_jsonl, write_parallel_jsonl, ParallelRecord};
pub use license::{CorpusLicenseRecord, LicenseLedger, LicensePolicy};
pub use license_audit::{classify_license_spdx, enforce_rights_cleared_corpus, LicenseAuditReport, LicenseStatus};
pub use markdown_doc::{parse_markdown_blocks, reconstruct_markdown, MarkdownBlock, MarkdownBlockKind};
pub use opus_formats::{
    default_rights_cleared_opus_catalog, format_opus_moses_url, language_id_to_opus_tag,
    OpusDatasetCatalogEntry,
};
pub use parallel_validator::{
    sanitize_parallel_text, validate_and_sanitize_corpus, ValidationSummary,
};
pub use partition::{
    build_frozen_splits, PartitionConfig, SplitManifest, SplitStats,
};
pub use quality_filter::{inspect_pair_hygiene, CleaningVerdict};
pub use sgml_flores::{pair_sgml_documents, parse_parallel_tsv, parse_wmt_sgml, SgmlSegment};
pub use sharded_writer::{ShardMeta, ShardedCorpusManifest, ShardedCorpusWriter};
pub use srt_vtt::{parse_subtitles, render_subtitles, SubtitleCue};
pub use synth_cs::generate_code_switch_probe_suite;
pub use synth_probes::{generate_eval_probe_pack, DiagnosticProbeCase};
pub use tmx_xliff::{parse_tmx_records, parse_xliff_records};
