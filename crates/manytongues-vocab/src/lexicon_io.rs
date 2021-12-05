//! Versioned bilingual lexicon and phrase-table serializer (`.mtlex`) with SHA-256 verification.

use std::fs;
use std::path::Path;

use manytongues_spec::{ErrorCode, LanguageId, ManyTonguesError, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::ibm1::LexiconEntry;
use crate::phrase_table::PhraseEntry;

pub const LEXICON_SCHEMA_VERSION: &str = "manytongues.lexicon.v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BilingualLexiconArtifact {
    pub schema_version: String,
    pub source_lang: LanguageId,
    pub target_lang: LanguageId,
    pub word_entries: Vec<LexiconEntry>,
    pub phrase_entries: Vec<PhraseEntry>,
    pub payload_sha256: String,
}

impl BilingualLexiconArtifact {
    pub fn compute_digest(&self) -> String {
        let mut h = Sha256::new();
        h.update(self.schema_version.as_bytes());
        h.update(self.source_lang.as_str().as_bytes());
        h.update(self.target_lang.as_str().as_bytes());
        h.update(self.word_entries.len().to_le_bytes());
        h.update(self.phrase_entries.len().to_le_bytes());
        for w in &self.word_entries {
            h.update(w.source_word.as_bytes());
            h.update(w.target_word.as_bytes());
        }
        hex::encode(h.finalize())
    }
}

pub fn save_lexicon_file(mut art: BilingualLexiconArtifact, path: &Path) -> Result<String> {
    art.schema_version = LEXICON_SCHEMA_VERSION.to_string();
    art.payload_sha256 = art.compute_digest();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Create dir failed: {e}"))
        })?;
    }
    let bytes = serde_json::to_vec_pretty(&art).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Serialize lexicon: {e}"))
    })?;
    let tmp = path.with_extension("mtlex.tmp");
    fs::write(&tmp, bytes).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Write lexicon: {e}"))
    })?;
    fs::rename(&tmp, path).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Rename lexicon: {e}"))
    })?;
    Ok(art.payload_sha256)
}

pub fn load_lexicon_file(path: &Path) -> Result<BilingualLexiconArtifact> {
    let raw = fs::read(path).map_err(|e| {
        ManyTonguesError::new(ErrorCode::IoFailure, format!("Read lexicon: {e}"))
    })?;
    let art: BilingualLexiconArtifact = serde_json::from_slice(&raw).map_err(|e| {
        ManyTonguesError::new(ErrorCode::InvalidConfig, format!("Parse lexicon: {e}"))
    })?;
    if art.schema_version != LEXICON_SCHEMA_VERSION {
        return Err(ManyTonguesError::new(
            ErrorCode::InvalidSchemaVersion,
            format!("Unsupported lexicon schema '{}'", art.schema_version),
        ));
    }
    let actual = art.compute_digest();
    if actual != art.payload_sha256 {
        return Err(ManyTonguesError::new(
            ErrorCode::ArtifactChecksumMismatch,
            format!("Lexicon checksum mismatch: expected {}, got {}", art.payload_sha256, actual),
        ));
    }
    Ok(art)
}
