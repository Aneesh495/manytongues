import React, { useState } from "react";
import { exportUrl, reviseSegment, translateStream, translateText } from "../api";
import { AlignmentHeatmap } from "./AlignmentHeatmap";
import { RevisionDiffViewer } from "./RevisionDiffViewer";
import { downloadTextBlob } from "../utils/parsers";
import { buildClientTmxDocument, buildXliff12Document } from "../utils/tmx_export";
import type {
  DomainHint,
  ExportFormat,
  GlossaryRule,
  LanguageDescriptor,
  RouteMode,
  StyleHint,
  TranslationResult,
} from "../types";

interface Props {
  languages: LanguageDescriptor[];
  glossary: GlossaryRule[];
  protectedBrands: string[];
  onSetBrands: (brands: string[]) => void;
}

const SAMPLE_PRODUCT_NOTE =
  "NovaCore v2.4 reduces inference latency by 34.5% across 12 shards; note that latency budget remains strict (परिवर्तनशील नहीं). Contact ops@novacore.io for €490 enterprise tiers.";

export const WorkbenchTab: React.FC<Props> = ({
  languages,
  glossary,
  protectedBrands,
  onSetBrands,
}) => {
  const [sourceLang, setSourceLang] = useState<string>("auto");
  const [targetLang, setTargetLang] = useState<string>("fra_Latn");
  const [style, setStyle] = useState<StyleHint>("technical");
  const [domain, setDomain] = useState<DomainHint>("product_note");
  const [routeMode, setRouteMode] = useState<RouteMode>("compare_direct_and_pivot");
  const [useStream, setUseStream] = useState<boolean>(true);
  const [text, setText] = useState<string>(SAMPLE_PRODUCT_NOTE);
  const [brandInput, setBrandInput] = useState<string>("");
  const [streamPreview, setStreamPreview] = useState<string>("");
  const [result, setResult] = useState<TranslationResult | null>(null);
  const [loading, setLoading] = useState<boolean>(false);
  const [error, setError] = useState<string | null>(null);
  const [editingIdx, setEditingIdx] = useState<number | null>(null);
  const [editDraft, setEditDraft] = useState<string>("");
  const [editReason, setEditReason] = useState<string>("");

  async function handleTranslate(e: React.FormEvent) {
    e.preventDefault();
    setLoading(true);
    setError(null);
    setStreamPreview("");
    try {
      const req = {
        text,
        source_lang: sourceLang === "auto" ? null : sourceLang,
        target_lang: targetLang,
        style,
        domain,
        route_mode: routeMode,
        glossary,
        protected_brands: protectedBrands,
        carryover_context: [],
      };
      const res = useStream
        ? await translateStream(req, (partial) => setStreamPreview(partial))
        : await translateText(req);
      setResult(res);
      setStreamPreview("");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Translation failed");
    } finally {
      setLoading(false);
    }
  }

  async function handleSaveRevision(segIndex: number) {
    if (!result) return;
    try {
      const updated = await reviseSegment({
        request_id: result.request_id,
        segment_index: segIndex,
        editor: "studio_reviewer",
        updated_text: editDraft,
        reason: editReason || "Manual post-edit",
      });
      setResult(updated);
      setEditingIdx(null);
      setEditDraft("");
      setEditReason("");
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to save revision");
    }
  }

  function addBrand() {
    const clean = brandInput.trim();
    if (clean && !protectedBrands.includes(clean)) {
      onSetBrands([...protectedBrands, clean]);
    }
    setBrandInput("");
  }

  const formatDownload = (fmt: ExportFormat) => {
    if (!result) return;
    window.open(exportUrl(result.request_id, fmt), "_blank");
  };

  return (
    <div className="workbench-grid">
      <form className="panel" onSubmit={handleTranslate}>
        <div className="panel-head">
          <h2>Translation Workbench</h2>
          <button
            type="button"
            className="btn-ghost"
            onClick={() => {
              setSourceLang("deu_Latn");
              setTargetLang("fra_Latn");
              setRouteMode("compare_direct_and_pivot");
              setText(SAMPLE_PRODUCT_NOTE);
            }}
          >
            Load Code-Switched Product Note
          </button>
        </div>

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
          <label>
            Style
            <select value={style} onChange={(e) => setStyle(e.target.value as StyleHint)}>
              <option value="neutral">Neutral</option>
              <option value="formal">Formal</option>
              <option value="informal">Informal</option>
              <option value="technical">Technical</option>
              <option value="concise">Concise</option>
            </select>
          </label>
          <label>
            Domain
            <select value={domain} onChange={(e) => setDomain(e.target.value as DomainHint)}>
              <option value="general">General</option>
              <option value="conversational">Conversational</option>
              <option value="encyclopedic">Encyclopedic</option>
              <option value="technical">Technical</option>
              <option value="product_note">Product Note</option>
              <option value="legal_compliance">Legal / Compliance</option>
            </select>
          </label>
          <label>
            Routing
            <select value={routeMode} onChange={(e) => setRouteMode(e.target.value as RouteMode)}>
              <option value="auto">Auto (Direct or Pivot)</option>
              <option value="direct_only">Direct Only</option>
              <option value="pivot_only">Pivot Only</option>
              <option value="compare_direct_and_pivot">Compare Direct vs Pivot</option>
            </select>
          </label>
        </div>

        <label className="text-block-label">
          Source Document (UTF-8 / Multi-Script / Code-Switched)
          <textarea
            dir="auto"
            rows={5}
            value={text}
            onChange={(e) => setText(e.target.value)}
            placeholder="Enter text to translate..."
          />
        </label>

        <div className="brands-bar">
          <div className="brand-chips">
            <span className="muted">Protected brands:</span>
            {protectedBrands.map((b) => (
              <span key={b} className="chip">
                {b}
                <button
                  type="button"
                  onClick={() => onSetBrands(protectedBrands.filter((x) => x !== b))}
                >
                  x
                </button>
              </span>
            ))}
          </div>
          <div className="brand-add">
            <input
              type="text"
              value={brandInput}
              onChange={(e) => setBrandInput(e.target.value)}
              placeholder="Add protected brand"
            />
            <button type="button" className="btn-secondary" onClick={addBrand}>
              Add
            </button>
          </div>
        </div>

        <div className="action-bar">
          <label className="inline-check">
            <input
              type="checkbox"
              checked={useStream}
              onChange={(e) => setUseStream(e.target.checked)}
            />
            SSE streaming decode
          </label>
          <span className="muted">Active glossary rules: {glossary.length}</span>
          <button type="submit" className="btn-primary" disabled={loading}>
            {loading ? "Translating..." : "Translate"}
          </button>
        </div>

        {error && <div className="alert-error">{error}</div>}
        {streamPreview && (
          <div className="stream-box">
            <strong>Streaming output:</strong> {streamPreview}
          </div>
        )}
      </form>

      {result && (
        <div className="panel">
          <div className="panel-head">
            <div>
              <h2>Output & Direct/Pivot Comparison</h2>
              <p className="muted">
                Detected: <code>{result.detected_source_lang}</code> (conf{" "}
                {result.source_detection_confidence.toFixed(2)}) | Target:{" "}
                <code>{result.target_lang}</code> | Latency:{" "}
                {result.metrics.latency_ms.toFixed(1)} ms | Placeholders:{" "}
                {result.metrics.placeholders_preserved}/{result.metrics.placeholders_expected}
              </p>
            </div>
            <div className="export-row">
              {(["jsonl", "tmx", "tsv", "markdown"] as ExportFormat[]).map((fmt) => (
                <button
                  key={fmt}
                  type="button"
                  className="btn-secondary"
                  onClick={() => formatDownload(fmt)}
                >
                  Export {fmt.toUpperCase()}
                </button>
              ))}
              <button
                type="button"
                className="btn-ghost"
                onClick={() =>
                  downloadTextBlob(
                    `manytongues-${result.request_id.slice(0, 8)}.xliff`,
                    buildXliff12Document(result),
                    "application/xml;charset=utf-8"
                  )
                }
              >
                Save XLIFF 1.2
              </button>
              <button
                type="button"
                className="btn-ghost"
                onClick={() =>
                  downloadTextBlob(
                    `manytongues-${result.request_id.slice(0, 8)}.local.tmx`,
                    buildClientTmxDocument(result),
                    "application/xml;charset=utf-8"
                  )
                }
              >
                Local TMX
              </button>
            </div>
          </div>

          {!result.status.startsWith("validated") && (
            <div className="alert-warn">
              Route status is <strong>{result.status}</strong> (confidence capped at{" "}
              {result.confidence.toFixed(2)}). Do not treat unvalidated or degraded output as
              production-verified.
            </div>
          )}

          <div className="compare-grid">
            <div className="output-card">
              <div className="card-meta">
                <span className={`badge badge-${result.status}`}>{result.status}</span>
                <span>Route: {result.route.hops.join(" -> ")}</span>
                <span>Confidence: {(result.confidence * 100).toFixed(1)}%</span>
              </div>
              <p className="translated-copy" dir="auto">
                {result.translation}
              </p>
              {result.transliteration && (
                <p className="translit-line">Transliteration: {result.transliteration}</p>
              )}
              <p className="muted">{result.route.rationale}</p>
            </div>

            {result.pivot_comparison && (
              <div className="output-card pivot-card">
                <div className="card-meta">
                  <span className={`badge badge-${result.pivot_comparison.status}`}>
                    pivot: {result.pivot_comparison.status}
                  </span>
                  <span>Route: {result.pivot_comparison.route.hops.join(" -> ")}</span>
                  <span>Confidence: {(result.pivot_comparison.confidence * 100).toFixed(1)}%</span>
                </div>
                <p className="translated-copy" dir="auto">
                  {result.pivot_comparison.translation}
                </p>
                <p className="muted">{result.pivot_comparison.route.rationale}</p>
              </div>
            )}
          </div>

          <h3>Side-by-Side Segment Alignment & Editable Provenance</h3>
          <div className="segments-table">
            {result.segments.map((seg) => (
              <div key={seg.index} className="seg-row">
                <div className="seg-col">
                  <div className="seg-head">
                    <span>Segment #{seg.index + 1}</span>
                    <span className="muted">spans: {seg.source_spans.length}</span>
                  </div>
                  <p dir="auto">{seg.source_text}</p>
                  {seg.placeholders.length > 0 && (
                    <div className="pill-row">
                      {seg.placeholders.map((p) => (
                        <span
                          key={p.token}
                          className={`pill ${p.preserved_in_target ? "pill-ok" : "pill-bad"}`}
                        >
                          {p.token} = {p.original_surface}
                        </span>
                      ))}
                    </div>
                  )}
                </div>

                <div className="seg-col">
                  <div className="seg-head">
                    <span>Aligned Translation (conf {(seg.confidence * 100).toFixed(0)}%)</span>
                    <button
                      type="button"
                      className="btn-ghost"
                      onClick={() => {
                        setEditingIdx(seg.index);
                        setEditDraft(seg.target_text);
                      }}
                    >
                      Edit segment
                    </button>
                  </div>

                  {editingIdx === seg.index ? (
                    <div className="edit-box">
                      <textarea
                        dir="auto"
                        rows={3}
                        value={editDraft}
                        onChange={(e) => setEditDraft(e.target.value)}
                      />
                      <input
                        type="text"
                        placeholder="Revision note"
                        value={editReason}
                        onChange={(e) => setEditReason(e.target.value)}
                      />
                      <div className="edit-actions">
                        <button
                          type="button"
                          className="btn-primary"
                          onClick={() => handleSaveRevision(seg.index)}
                        >
                          Commit Revision
                        </button>
                        <button
                          type="button"
                          className="btn-secondary"
                          onClick={() => setEditingIdx(null)}
                        >
                          Cancel
                        </button>
                      </div>
                    </div>
                  ) : (
                    <p dir="auto">{seg.target_text}</p>
                  )}

                  {seg.glossary_checks.length > 0 && (
                    <div className="pill-row">
                      {seg.glossary_checks.map((g) => (
                        <span
                          key={g.rule_id}
                          className={`pill ${g.observed_in_target ? "pill-ok" : "pill-bad"}`}
                        >
                          {g.source_term} -&gt; {g.expected_target} ({g.enforcement_applied})
                        </span>
                      ))}
                    </div>
                  )}
                  <AlignmentHeatmap segment={seg} />
                </div>
              </div>
            ))}
          </div>

          <RevisionDiffViewer revisions={result.provenance.revisions} />
        </div>
      )}
    </div>
  );
};
