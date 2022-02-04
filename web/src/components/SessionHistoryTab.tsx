import React, { useEffect, useState } from "react";
import { exportUrl } from "../api";
import type { ExportFormat, GlossaryRule } from "../types";

interface SessionSummaryItem {
  request_id: string;
  detected_source_lang: string;
  target_lang: string;
  status: string;
  confidence: number;
  segment_count: number;
  revision_count: number;
  preview_source: string;
  preview_target: string;
  created_at: string;
}

interface ValidateGlossaryResult {
  valid: boolean;
  total_rules: number;
  duplicate_ids: string[];
  empty_terms: number;
  conflicts: Array<{
    source_term: string;
    pair: string;
    target_terms: string[];
    severity: string;
  }>;
}

interface Props {
  glossary: GlossaryRule[];
}

export const SessionHistoryTab: React.FC<Props> = ({ glossary }) => {
  const [sessions, setSessions] = useState<SessionSummaryItem[]>([]);
  const [loading, setLoading] = useState(false);
  const [filterText, setFilterText] = useState("");
  const [validation, setValidation] = useState<ValidateGlossaryResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  async function refreshSessions() {
    setLoading(true);
    setError(null);
    try {
      const resp = await fetch("/api/v1/sessions?limit=50");
      if (!resp.ok) {
        throw new Error(`HTTP ${resp.status}`);
      }
      const data = await resp.json();
      setSessions(data.sessions ?? []);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Failed to load sessions");
    } finally {
      setLoading(false);
    }
  }

  async function validateGlossary() {
    try {
      const resp = await fetch("/api/v1/glossary/validate", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ rules: glossary }),
      });
      if (resp.ok) {
        setValidation(await resp.json());
      }
    } catch {
      // ignore validation failure in disconnected offline view
    }
  }

  useEffect(() => {
    refreshSessions();
    validateGlossary();
  }, [glossary]);

  const filtered = sessions.filter(
    (s) =>
      s.detected_source_lang.toLowerCase().includes(filterText.toLowerCase()) ||
      s.target_lang.toLowerCase().includes(filterText.toLowerCase()) ||
      s.preview_source.toLowerCase().includes(filterText.toLowerCase()) ||
      s.request_id.toLowerCase().includes(filterText.toLowerCase())
  );

  return (
    <div className="panel">
      <div className="panel-head">
        <div>
          <h2>Persisted SQLite Session History & Glossary Audit</h2>
          <p className="muted">
            Inspects stored translation requests, human revision counts, and glossary consistency
            against the Rust backend store.
          </p>
        </div>
        <div className="export-row">
          <input
            type="text"
            placeholder="Filter ID, pair, or source..."
            value={filterText}
            onChange={(e) => setFilterText(e.target.value)}
          />
          <button type="button" className="btn-secondary" onClick={refreshSessions} disabled={loading}>
            {loading ? "Refreshing..." : "Refresh Sessions"}
          </button>
        </div>
      </div>

      {validation && (
        <div className={validation.valid ? "output-card" : "alert-warn"} style={{ marginBottom: "1rem" }}>
          <strong>Active Glossary Audit:</strong> {validation.total_rules} rule(s),{" "}
          {validation.conflicts.length} conflict(s), {validation.empty_terms} empty entry(s),{" "}
          {validation.duplicate_ids.length} duplicate ID(s).
          {validation.conflicts.map((c, i) => (
            <div key={i} className="muted">
              Conflict on <code>{c.pair}</code> term <code>{c.source_term}</code> -&gt;{" "}
              {c.target_terms.join(" vs ")}
            </div>
          ))}
        </div>
      )}

      {error && <div className="alert-error">{error}</div>}

      {filtered.length === 0 ? (
        <p className="muted">
          No persisted translation sessions match filter yet. Run a translation in Workbench to populate SQLite history.
        </p>
      ) : (
        <table className="data-table">
          <thead>
            <tr>
              <th>Request ID</th>
              <th>Pair</th>
              <th>Status</th>
              <th>Conf</th>
              <th>Segs / Revs</th>
              <th>Source / Target Preview</th>
              <th>Provenance Exports</th>
            </tr>
          </thead>
          <tbody>
            {filtered.map((item) => (
              <tr key={item.request_id}>
                <td><code>{item.request_id.slice(0, 8)}</code></td>
                <td>
                  <code>{item.detected_source_lang} -&gt; {item.target_lang}</code>
                </td>
                <td>{item.status}</td>
                <td>{(item.confidence * 100).toFixed(0)}%</td>
                <td>
                  {item.segment_count} / {item.revision_count}
                </td>
                <td>
                  <div>{item.preview_source}</div>
                  <div className="muted" dir="auto">{item.preview_target}</div>
                </td>
                <td>
                  <div className="export-row">
                    {(["jsonl", "tmx", "markdown"] as ExportFormat[]).map((fmt) => (
                      <a
                        key={fmt}
                        className="btn-ghost"
                        href={exportUrl(item.request_id, fmt)}
                        target="_blank"
                        rel="noreferrer"
                      >
                        {fmt.toUpperCase()}
                      </a>
                    ))}
                  </div>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
};
