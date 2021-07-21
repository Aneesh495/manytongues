//! Versioned `.mtvoc` serialization with SHA-256 integrity envelope.

use std::fs;
use std::path::Path;

use manytongues_spec::{ErrorCode, ManyTonguesError, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::unigram::UnigramVocab;

pub const VOCAB_SCHEMA_VERSION: &str = "manytongues.vocab.v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct VocabEnvelope {
    schema_version: String,
    payload_sha256: String,
    vocab: UnigramVocab,
}

fn canonical_vocab_digest(vocab: &UnigramVocab) -> String {
    let mut hasher = Sha256::new();
    hasher.update(vocab.schema_version.as_bytes());
    hasher.update(vocab.pieces.len().to_le_bytes());
    for p in &vocab.pieces {
        hasher.update(p.piece.as_bytes());
        hasher.update([u8::from(p.is_control)]);
        let scaled = (p.log_prob * 1_000_000.0).round() as i64;
        hasher.update(scaled.to_le_bytes());
    }
    hex::encode(hasher.finalize())
}

/// Atomically writes a trained Unigram vocabulary with SHA-256 digest verification.
pub fn save_vocab_file(vocab: &UnigramVocab, path: &Path) -> Result<String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            ManyTonguesError::new(
                ErrorCode::IoFailure,
                format!("Failed to create vocab directory {}: {e}", parent.display()),
            )
        })?;
    }
    let digest = canonical_vocab_digest(vocab);
    let env = VocabEnvelope {
        schema_version: VOCAB_SCHEMA_VERSION.to_string(),
        payload_sha256: digest.clone(),
        vocab: vocab.clone(),
    };
    let tmp_path = path.with_extension("mtvoc.tmp");
    let encoded = serde_json::to_vec_pretty(&env).map_err(|e| {
        ManyTonguesError::new(ErrorCode::VocabLoadFailure, format!("Encode error: {e}"))
    })?;
    fs::write(&tmp_path, encoded).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Write vocab error: {e}"))
    })?;
    fs::rename(&tmp_path, path).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Rename vocab error: {e}"))
    })?;
    Ok(digest)
}

/// Loads and verifies a `.mtvoc` vocabulary file, rejecting schema mismatches or corrupted payloads.
pub fn load_vocab_file(path: &Path) -> Result<(UnigramVocab, String)> {
    let bytes = fs::read(path).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::VocabLoadFailure,
            format!("Cannot read vocab {}: {e}", path.display()),
        )
    })?;
    let mut env: VocabEnvelope = serde_json::from_slice(&bytes).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::VocabLoadFailure,
            format!("Corrupt vocab JSON {}: {e}", path.display()),
        )
    })?;
    if env.schema_version != VOCAB_SCHEMA_VERSION {
        return Err(ManyTonguesError::new(
            ErrorCode::InvalidSchemaVersion,
            format!(
                "Unsupported vocab schema '{}'; expected '{}'",
                env.schema_version, VOCAB_SCHEMA_VERSION
            ),
        ));
    }
    let actual_digest = canonical_vocab_digest(&env.vocab);
    if actual_digest != env.payload_sha256 {
        return Err(ManyTonguesError::new(
            ErrorCode::ArtifactChecksumMismatch,
            format!(
                "Vocab checksum mismatch for {}: expected {}, got {}",
                path.display(),
                env.payload_sha256,
                actual_digest
            ),
        ));
    }
    env.vocab.rebuild_index();
    Ok((env.vocab, actual_digest))
}
