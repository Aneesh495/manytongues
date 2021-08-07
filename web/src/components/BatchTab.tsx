import React, { useEffect, useState } from "react";
import { controlBatchJob, exportUrl, getBatchJob, submitBatchJob } from "../api";
import type { BatchJobRecord, GlossaryRule, LanguageDescriptor } from "../types";

interface Props {
  languages: LanguageDescriptor[];
  glossary: GlossaryRule[];
  protectedBrands: string[];
}

export const BatchTab: React.FC<Props> = ({ languages, glossary, protectedBrands }) => {
  const [rawDoc, setRawDoc] = useState(
    "NovaCore deploys across 4 regions with 99.95% uptime.\nLatency budget stays below 45 ms per request.\nContact ops@novacore.io for localized runbooks."
  );
  const [sourceLang, setSourceLang] = useState("auto");
  const [targetLang, setTargetLang] = useState("spa_Latn");
  const [job, setJob] = useState<BatchJobRecord | null>(null);
  const [resumeId, setResumeId] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!job || ["completed", "cancelled", "failed", "paused"].includes(job.status)) {
      return;
    }
    const timer = setInterval(async () => {
      try {
        const latest = await getBatchJob(job.job_id);
        setJob(latest);
      } catch {
        // ignore transient poll errors
      }
    }, 600);
    return () => clearInterval(timer);
  }, [job]);

  async function handleSubmit(e: React.FormEvent) {
    e.preventDefault();
    setError(null);
    const segments = rawDoc
      .split("\n")
      .map((s) => s.trim())
      .filter(Boolean);
    try {
      const created = await submitBatchJob({
        segments,
        source_lang: sourceLang === "auto" ? null : sourceLang,
        target_lang: targetLang,
        style: "technical",
        domain: "product_note",
        route_mode: "auto",
        glossary,
        protected_brands: protectedBrands,
      });
      setJob(created);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Batch submission failed");
    }
  }

  async function handleControl(action: "pause" | "resume" | "cancel") {
    if (!job) return;
    try {
      const updated = await controlBatchJob(job.job_id, action);
      setJob(updated);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Control failed");
    }
  }

  async function handleLookup() {
    if (!resumeId.trim()) return;
    setError(null);
    try {
      const found = await getBatchJob(resumeId.trim());
      setJob(found);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Job lookup failed");
    }
  }

  return (
    <div className="panel">
      <h2>Batch Document Queue & Crash-Safe Resume</h2>
      <form onSubmit={handleSubmit}>
        <div className="controls-row">
          <label>
            Source
            <select value={sourceLang} onChange={(e) => setSourceLang(e.target.value)}>
              <option value="auto">Auto-detect</option>
              {languages.map((l) => (
                <option key={l.id} value={l.id}>
                  {l.name} ({l.id})
                </option>
              ))}
            </select>
          </label>
          <label>
            Target
            <select value={targetLang} onChange={(e) => setTargetLang(e.target.value)}>
              {languages.map((l) => (
                <option key={l.id} value={l.id}>
                  {l.name} ({l.id})
                </option>
              ))}
            </select>
          </label>
        </div>

        <label className="text-block-label">
          Document Segments (one line per segment)
          <textarea rows={6} value={rawDoc} onChange={(e) => setRawDoc(e.target.value)} />
        </label>

        <div className="action-bar">
          <button type="submit" className="btn-primary">
            Submit Batch Job
          </button>
          <div className="brand-add">
            <input
              type="text"
              placeholder="Resume existing job UUID"
              value={resumeId}
              onChange={(e) => setResumeId(e.target.value)}
            />
            <button type="button" className="btn-secondary" onClick={handleLookup}>
              Load Job
            </button>
          </div>
        </div>
      </form>

      {error && <div className="alert-error">{error}</div>}

      {job && (
        <div className="batch-card">
          <div className="card-meta">
            <span>Job: <code>{job.job_id}</code></span>
            <span className="badge">{job.status}</span>
            <span>
              Progress: {job.completed_segments} / {job.total_segments}
            </span>
          </div>
          <div className="action-bar">
            <button type="button" className="btn-secondary" onClick={() => handleControl("pause")}>
              Pause
            </button>
            <button type="button" className="btn-secondary" onClick={() => handleControl("resume")}>
              Resume
            </button>
            <button type="button" className="btn-secondary" onClick={() => handleControl("cancel")}>
              Cancel
            </button>
            {job.result && (
              <a
                className="btn-primary"
                href={exportUrl(job.result.request_id, "jsonl")}
                target="_blank"
                rel="noreferrer"
              >
                Download JSONL Results
              </a>
            )}
          </div>
          {job.result && (
            <pre className="result-pre">{job.result.translation}</pre>
          )}
        </div>
      )}
    </div>
  );
};
