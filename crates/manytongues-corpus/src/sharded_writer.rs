//! Bounded streaming shard rotator writing parallel JSONL shards with per-shard SHA-256 manifests.

use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use manytongues_spec::{ErrorCode, ManyTonguesError, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::io::ParallelRecord;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShardMeta {
    pub shard_index: usize,
    pub filename: String,
    pub record_count: usize,
    pub byte_size: usize,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShardedCorpusManifest {
    pub total_records: usize,
    pub total_bytes: usize,
    pub shards: Vec<ShardMeta>,
}

/// Streams records into bounded JSONL shard files rotating at `max_records` or `max_bytes`.
pub struct ShardedCorpusWriter {
    out_dir: PathBuf,
    prefix: String,
    max_records_per_shard: usize,
    max_bytes_per_shard: usize,
    current_idx: usize,
    current_records: usize,
    current_bytes: usize,
    writer: Option<BufWriter<File>>,
    hasher: Sha256,
    shards: Vec<ShardMeta>,
}

impl ShardedCorpusWriter {
    pub fn new(
        out_dir: &Path,
        prefix: impl Into<String>,
        max_records_per_shard: usize,
        max_bytes_per_shard: usize,
    ) -> Result<Self> {
        fs::create_dir_all(out_dir).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Create shard dir: {e}"))
        })?;
        Ok(Self {
            out_dir: out_dir.to_path_buf(),
            prefix: prefix.into(),
            max_records_per_shard: max_records_per_shard.max(1),
            max_bytes_per_shard: max_bytes_per_shard.max(1024),
            current_idx: 0,
            current_records: 0,
            current_bytes: 0,
            writer: None,
            hasher: Sha256::new(),
            shards: Vec::new(),
        })
    }

    pub fn write_record(&mut self, rec: &ParallelRecord) -> Result<()> {
        if self.writer.is_none() {
            self.open_next_shard()?;
        }
        let mut line = serde_json::to_vec(rec).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Serialize shard rec: {e}"))
        })?;
        line.push(b'\n');

        if self.current_records >= self.max_records_per_shard
            || (self.current_records > 0 && self.current_bytes + line.len() > self.max_bytes_per_shard)
        {
            self.close_current_shard()?;
            self.open_next_shard()?;
        }

        if let Some(ref mut w) = self.writer {
            w.write_all(&line).map_err(|e| {
                ManyTonguesError::new(ErrorCode::IoFailure, format!("Write shard line: {e}"))
            })?;
            self.hasher.update(&line);
            self.current_records += 1;
            self.current_bytes += line.len();
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<ShardedCorpusManifest> {
        self.close_current_shard()?;
        let total_records = self.shards.iter().map(|s| s.record_count).sum();
        let total_bytes = self.shards.iter().map(|s| s.byte_size).sum();
        Ok(ShardedCorpusManifest {
            total_records,
            total_bytes,
            shards: self.shards,
        })
    }

    fn open_next_shard(&mut self) -> Result<()> {
        let fname = format!("{}_{:04}.jsonl", self.prefix, self.current_idx);
        let path = self.out_dir.join(&fname);
        let file = File::create(&path).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Create shard {}: {e}", path.display()))
        })?;
        self.writer = Some(BufWriter::new(file));
        self.current_records = 0;
        self.current_bytes = 0;
        self.hasher = Sha256::new();
        Ok(())
    }

    fn close_current_shard(&mut self) -> Result<()> {
        let Some(mut w) = self.writer.take() else {
            return Ok(());
        };
        w.flush().map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Flush shard: {e}"))
        })?;
        let fname = format!("{}_{:04}.jsonl", self.prefix, self.current_idx);
        let digest = hex::encode(std::mem::take(&mut self.hasher).finalize());
        self.shards.push(ShardMeta {
            shard_index: self.current_idx,
            filename: fname,
            record_count: self.current_records,
            byte_size: self.current_bytes,
            sha256: digest,
        });
        self.current_idx += 1;
        Ok(())
    }
}
