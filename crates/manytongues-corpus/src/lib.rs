//! Corpus ingestion, rights-cleared license verification, document and near-duplicate
//! deduplication, sentence alignment, language-balanced partitioning, and split freezing.

pub mod align;
pub mod audit;
pub mod dedup;
pub mod io;
pub mod license;
pub mod partition;
pub mod tmx_xliff;

pub use align::{align_documents, filter_parallel_pair, AlignmentConfig, PairFilterOutcome};
pub use audit::{audit_corpus_balance, CorpusAuditReport};
pub use dedup::{simhash64, verify_no_split_leakage, Deduplicator, DedupStats};
pub use io::{read_moses_sharded, read_parallel_jsonl, write_parallel_jsonl, ParallelRecord};
pub use license::{CorpusLicenseRecord, LicenseLedger, LicensePolicy};
pub use partition::{
    build_frozen_splits, PartitionConfig, SplitManifest, SplitStats,
};
pub use tmx_xliff::{parse_tmx_records, parse_xliff_records};
