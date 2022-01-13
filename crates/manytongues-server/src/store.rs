//! SQLite persistent store for translation results, revision history, and resumable batch jobs.

use std::path::Path;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use manytongues_spec::{ErrorCode, ManyTonguesError, Result, RevisionEntry, TranslationResult};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Running,
    Paused,
    Completed,
    Cancelled,
    Failed,
}

impl JobStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
            Self::Failed => "failed",
        }
    }

    pub fn from_str_val(s: &str) -> Self {
        match s {
            "running" => Self::Running,
            "paused" => Self::Paused,
            "completed" => Self::Completed,
            "cancelled" => Self::Cancelled,
            "failed" => Self::Failed,
            _ => Self::Queued,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchJobRecord {
    pub job_id: String,
    pub status: JobStatus,
    pub source_lang: Option<String>,
    pub target_lang: String,
    pub total_segments: usize,
    pub completed_segments: usize,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub result: Option<TranslationResult>,
    pub error_message: Option<String>,
}

/// Thread-safe SQLite store enabling crash recovery, revision auditing, and batch resume.
#[derive(Clone)]
pub struct TranslationStore {
    conn: Arc<Mutex<Connection>>,
}

impl TranslationStore {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                ManyTonguesError::new(ErrorCode::IoFailure, format!("Create db dir: {e}"))
            })?;
        }
        let conn = Connection::open(path).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Open SQLite failed: {e}"))
        })?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS translations (
                request_id TEXT PRIMARY KEY,
                payload_json TEXT NOT NULL,
                created_at TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS batch_jobs (
                job_id TEXT PRIMARY KEY,
                status TEXT NOT NULL,
                source_lang TEXT,
                target_lang TEXT NOT NULL,
                segments_json TEXT NOT NULL,
                total_segments INTEGER NOT NULL,
                completed_segments INTEGER NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                result_json TEXT,
                error_message TEXT
            );",
        )
        .map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Init SQLite schema: {e}"))
        })?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn save_translation(&self, res: &TranslationResult) -> Result<()> {
        let json = serde_json::to_string(res).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Serialize translation: {e}"))
        })?;
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO translations (request_id, payload_json, created_at) VALUES (?1, ?2, ?3)",
            params![res.request_id, json, res.provenance.created_at.to_rfc3339()],
        )
        .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("SQLite insert: {e}")))?;
        Ok(())
    }

    pub fn get_translation(&self, request_id: &str) -> Result<Option<TranslationResult>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT payload_json FROM translations WHERE request_id = ?1")
            .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Prepare: {e}")))?;
        let mut rows = stmt
            .query(params![request_id])
            .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Query: {e}")))?;
        if let Some(row) = rows
            .next()
            .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Row: {e}")))?
        {
            let json: String = row.get(0).map_err(|e| {
                ManyTonguesError::new(ErrorCode::IoFailure, format!("Col: {e}"))
            })?;
            let parsed: TranslationResult = serde_json::from_str(&json).map_err(|e| {
                ManyTonguesError::new(ErrorCode::IoFailure, format!("Decode JSON: {e}"))
            })?;
            Ok(Some(parsed))
        } else {
            Ok(None)
        }
    }

    /// Applies an audited post-edit revision onto a stored translation, preserving SHA-256 provenance.
    pub fn apply_revision(
        &self,
        request_id: &str,
        segment_index: usize,
        editor: String,
        updated_text: String,
        reason: Option<String>,
    ) -> Result<TranslationResult> {
        let mut res = self.get_translation(request_id)?.ok_or_else(|| {
            ManyTonguesError::new(
                ErrorCode::BatchJobNotFound,
                format!("Translation '{request_id}' not found"),
            )
        })?;
        let seg = res.segments.get_mut(segment_index).ok_or_else(|| {
            ManyTonguesError::new(
                ErrorCode::InvalidConfig,
                format!("Segment index {segment_index} out of bounds"),
            )
        })?;
        let prev = seg.target_text.clone();
        seg.target_text = updated_text.clone();
        let rev_num = (res.provenance.revisions.len() as u32) + 1;
        let ts = Utc::now();
        let entry_sha256 =
            RevisionEntry::compute_hash(rev_num, segment_index, &prev, &updated_text, &ts);
        res.provenance.revisions.push(RevisionEntry {
            revision: rev_num,
            segment_index,
            editor,
            previous_text: prev,
            updated_text,
            reason,
            timestamp: ts,
            entry_sha256,
        });
        res.translation = res
            .segments
            .iter()
            .map(|s| s.target_text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        self.save_translation(&res)?;
        Ok(res)
    }

    pub fn create_batch_job(
        &self,
        job_id: &str,
        source_lang: Option<String>,
        target_lang: &str,
        segments: &[String],
    ) -> Result<BatchJobRecord> {
        let now = Utc::now();
        let segs_json = serde_json::to_string(segments).map_err(|e| {
            ManyTonguesError::new(ErrorCode::IoFailure, format!("Serialize segments: {e}"))
        })?;
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO batch_jobs (job_id, status, source_lang, target_lang, segments_json, total_segments, completed_segments, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?7)",
            params![
                job_id,
                JobStatus::Queued.as_str(),
                source_lang,
                target_lang,
                segs_json,
                segments.len() as i64,
                now.to_rfc3339(),
            ],
        )
        .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Insert job: {e}")))?;
        Ok(BatchJobRecord {
            job_id: job_id.to_string(),
            status: JobStatus::Queued,
            source_lang,
            target_lang: target_lang.to_string(),
            total_segments: segments.len(),
            completed_segments: 0,
            created_at: now,
            updated_at: now,
            result: None,
            error_message: None,
        })
    }

    pub fn update_batch_job(
        &self,
        job_id: &str,
        status: JobStatus,
        completed_segments: usize,
        result: Option<&TranslationResult>,
        error_message: Option<String>,
    ) -> Result<()> {
        let res_json = result
            .map(serde_json::to_string)
            .transpose()
            .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("JSON: {e}")))?;
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE batch_jobs SET status = ?1, completed_segments = ?2, updated_at = ?3, result_json = COALESCE(?4, result_json), error_message = ?5 WHERE job_id = ?6",
            params![
                status.as_str(),
                completed_segments as i64,
                Utc::now().to_rfc3339(),
                res_json,
                error_message,
                job_id,
            ],
        )
        .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Update job: {e}")))?;
        Ok(())
    }

    pub fn get_batch_job(&self, job_id: &str) -> Result<(BatchJobRecord, Vec<String>)> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT status, source_lang, target_lang, segments_json, total_segments, completed_segments, created_at, updated_at, result_json, error_message FROM batch_jobs WHERE job_id = ?1")
            .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Prepare: {e}")))?;
        let mut rows = stmt
            .query(params![job_id])
            .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Query: {e}")))?;
        let row = rows
            .next()
            .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Row: {e}")))?
            .ok_or_else(|| {
                ManyTonguesError::new(
                    ErrorCode::BatchJobNotFound,
                    format!("Batch job '{job_id}' not found"),
                )
            })?;

        let status_s: String = row.get(0).unwrap();
        let source_lang: Option<String> = row.get(1).unwrap();
        let target_lang: String = row.get(2).unwrap();
        let segs_json: String = row.get(3).unwrap();
        let total: i64 = row.get(4).unwrap();
        let completed: i64 = row.get(5).unwrap();
        let created_s: String = row.get(6).unwrap();
        let updated_s: String = row.get(7).unwrap();
        let res_json: Option<String> = row.get(8).unwrap();
        let err_msg: Option<String> = row.get(9).unwrap();

        let segments: Vec<String> = serde_json::from_str(&segs_json).unwrap_or_default();
        let result: Option<TranslationResult> =
            res_json.and_then(|s| serde_json::from_str(&s).ok());
        let created_at = DateTime::parse_from_rfc3339(&created_s)
            .map(|d| d.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());
        let updated_at = DateTime::parse_from_rfc3339(&updated_s)
            .map(|d| d.with_timezone(&Utc))
            .unwrap_or_else(|_| Utc::now());

        Ok((
            BatchJobRecord {
                job_id: job_id.to_string(),
                status: JobStatus::from_str_val(&status_s),
                source_lang,
                target_lang,
                total_segments: total as usize,
                completed_segments: completed as usize,
                created_at,
                updated_at,
                result,
                error_message: err_msg,
            },
            segments,
        ))
    }

    pub fn list_recent_translations(&self, limit: usize) -> Result<Vec<TranslationResult>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn
            .prepare("SELECT payload_json FROM translations ORDER BY created_at DESC LIMIT ?1")
            .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Prepare: {e}")))?;
        let mut rows = stmt
            .query(params![limit.clamp(1, 200) as i64])
            .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Query: {e}")))?;
        let mut out = Vec::new();
        while let Some(row) = rows
            .next()
            .map_err(|e| ManyTonguesError::new(ErrorCode::IoFailure, format!("Row: {e}")))?
        {
            let json: String = row.get(0).map_err(|e| {
                ManyTonguesError::new(ErrorCode::IoFailure, format!("Col: {e}"))
            })?;
            if let Ok(parsed) = serde_json::from_str::<TranslationResult>(&json) {
                out.push(parsed);
            }
        }
        Ok(out)
    }
}
