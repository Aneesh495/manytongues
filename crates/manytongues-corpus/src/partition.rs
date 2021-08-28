//! Language-balanced corpus partitioning, held-out unseen reservation, and frozen split manifests.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Utc};
use manytongues_spec::{ErrorCode, ManyTonguesError, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::dedup::{verify_no_split_leakage, Deduplicator};
use crate::io::{write_parallel_jsonl, ParallelRecord};

/// Partitioning settings for deterministic split freezing prior to training.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartitionConfig {
    pub seed: u64,
    pub dev_per_pair: usize,
    pub test_per_pair: usize,
    pub max_train_per_pair: usize,
    pub reserved_unseen_langs: Vec<String>,
    pub reserved_unseen_pairs: Vec<(String, String)>,
}

impl Default for PartitionConfig {
    fn default() -> Self {
        Self {
            seed: 42,
            dev_per_pair: 320,
            test_per_pair: 320,
            max_train_per_pair: 24_000,
            reserved_unseen_langs: vec![
                "urd_Arab".to_string(),
                "bel_Cyrl".to_string(),
                "ben_Beng".to_string(),
            ],
            reserved_unseen_pairs: vec![
                ("mar_Deva".to_string(), "ukr_Cyrl".to_string()),
                ("pes_Arab".to_string(), "ell_Grek".to_string()),
                ("swh_Latn".to_string(), "bul_Cyrl".to_string()),
                ("hin_Deva".to_string(), "spa_Latn".to_string()),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitStats {
    pub total_rows: usize,
    pub per_pair: BTreeMap<String, usize>,
    pub per_domain: BTreeMap<String, usize>,
    pub sha256: String,
}

/// Immutable split manifest generated prior to model fitting.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitManifest {
    pub schema_version: String,
    pub created_at: DateTime<Utc>,
    pub seed: u64,
    pub train: SplitStats,
    pub dev: SplitStats,
    pub test: SplitStats,
    pub unseen_test: SplitStats,
    pub leakage_checked: bool,
}

/// Partitions deduplicated records into frozen train/dev/test/unseen_test JSONL shards
/// with deterministic pseudo-random per-pair shuffling and zero-leakage verification.
pub fn build_frozen_splits(
    records: Vec<ParallelRecord>,
    out_dir: &Path,
    cfg: &PartitionConfig,
) -> Result<SplitManifest> {
    let mut dedup = Deduplicator::new(2);
    let (clean, _stats) = dedup.deduplicate(records);

    let unseen_langs: HashSet<&str> = cfg
        .reserved_unseen_langs
        .iter()
        .map(String::as_str)
        .collect();
    let unseen_pairs: HashSet<(&str, &str)> = cfg
        .reserved_unseen_pairs
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();

    let mut unseen_test = Vec::new();
    let mut by_pair: BTreeMap<String, Vec<ParallelRecord>> = BTreeMap::new();

    for rec in clean {
        let s = rec.source_lang.as_str();
        let t = rec.target_lang.as_str();
        if unseen_langs.contains(s)
            || unseen_langs.contains(t)
            || unseen_pairs.contains(&(s, t))
            || unseen_pairs.contains(&(t, s))
        {
            unseen_test.push(rec);
        } else {
            let key = format!("{s}->{t}");
            by_pair.entry(key).or_default().push(rec);
        }
    }

    let mut train = Vec::new();
    let mut dev = Vec::new();
    let mut test = Vec::new();

    for (pair_key, mut rows) in by_pair {
        deterministic_shuffle(&mut rows, cfg.seed ^ hash_str(&pair_key));
        let n = rows.len();
        let test_n = cfg.test_per_pair.min(n / 4);
        let dev_n = cfg.dev_per_pair.min((n - test_n) / 4);
        let train_cap = cfg.max_train_per_pair.min(n.saturating_sub(test_n + dev_n));

        test.extend(rows.drain(..test_n));
        dev.extend(rows.drain(..dev_n));
        train.extend(rows.into_iter().take(train_cap));
    }

    // Enforce strict cross-pair sentence-level disjointness: any sentence occurring in
    // dev, test, or unseen_test (on either source or target side) is purged from train.
    let mut held_out_hashes = HashSet::with_capacity((dev.len() + test.len() + unseen_test.len()) * 2);
    for rec in dev.iter().chain(test.iter()).chain(unseen_test.iter()) {
        held_out_hashes.insert(crate::dedup::normalized_sha256(
            &rec.source_text,
            rec.source_lang.script(),
        ));
        held_out_hashes.insert(crate::dedup::normalized_sha256(
            &rec.target_text,
            rec.target_lang.script(),
        ));
    }
    train.retain(|rec| {
        let sh = crate::dedup::normalized_sha256(&rec.source_text, rec.source_lang.script());
        let th = crate::dedup::normalized_sha256(&rec.target_text, rec.target_lang.script());
        !held_out_hashes.contains(&sh) && !held_out_hashes.contains(&th)
    });

    verify_no_split_leakage(&train, &dev)?;
    verify_no_split_leakage(&train, &test)?;
    verify_no_split_leakage(&train, &unseen_test)?;

    let train_path = out_dir.join("train.jsonl");
    let dev_path = out_dir.join("dev.jsonl");
    let test_path = out_dir.join("test.jsonl");
    let unseen_path = out_dir.join("unseen_test.jsonl");

    write_parallel_jsonl(&train_path, &train)?;
    write_parallel_jsonl(&dev_path, &dev)?;
    write_parallel_jsonl(&test_path, &test)?;
    write_parallel_jsonl(&unseen_path, &unseen_test)?;

    let manifest = SplitManifest {
        schema_version: "manytongues.splits.v1".to_string(),
        created_at: Utc::now(),
        seed: cfg.seed,
        train: summarize_split(&train, &train_path)?,
        dev: summarize_split(&dev, &dev_path)?,
        test: summarize_split(&test, &test_path)?,
        unseen_test: summarize_split(&unseen_test, &unseen_path)?,
        leakage_checked: true,
    };

    let manifest_bytes = serde_json::to_vec_pretty(&manifest).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Manifest serialize error: {e}"))
    })?;
    std::fs::write(out_dir.join("split_manifest.json"), manifest_bytes).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Manifest write error: {e}"))
    })?;

    Ok(manifest)
}

fn summarize_split(rows: &[ParallelRecord], file_path: &Path) -> Result<SplitStats> {
    let mut per_pair = BTreeMap::new();
    let mut per_domain = BTreeMap::new();
    for r in rows {
        let pk = format!("{}->{}", r.source_lang, r.target_lang);
        *per_pair.entry(pk).or_insert(0) += 1;
        let dk = format!("{:?}", r.domain);
        *per_domain.entry(dk).or_insert(0) += 1;
    }
    let raw = std::fs::read(file_path).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Hash read error: {e}"))
    })?;
    Ok(SplitStats {
        total_rows: rows.len(),
        per_pair,
        per_domain,
        sha256: hex::encode(Sha256::digest(&raw)),
    })
}

fn hash_str(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn deterministic_shuffle<T>(items: &mut [T], mut state: u64) {
    if state == 0 {
        state = 0x9E3779B97F4A7C15;
    }
    for i in (1..items.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let j = (state as usize) % (i + 1);
        items.swap(i, j);
    }
}
