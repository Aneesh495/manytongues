import React, { useState } from "react";
import type { GlossaryRule, LanguageDescriptor } from "../types";
import { downloadTextBlob, parseClientSrt } from "../utils/parsers";

interface Props {
  languages: LanguageDescriptor[];
  glossary: GlossaryRule[];
  protectedBrands: string[];
}

const SAMPLE_MD = `# NovaCore Release Note

- Improved throughput by 34.5% across 12 shards.
- Contact ops@novacore.io for support.

\`\`\`bash
manytongues translate --target fra_Latn --text "Hello world"
\`\`\`
`;

const SAMPLE_SRT = `1
00:00:01,000 --> 00:00:04,200
NovaCore reduces latency by 34.5%.

2
00:00:04,500 --> 00:00:08,000
All 12 shards remain synchronized.
`;

export const DocumentStudioTab: React.FC<Props> = ({
  languages,
  glossary,
  protectedBrands,
}) => {
  const [docType, setDocType] = useState<"markdown" | "subtitles">("markdown");
  const [sourceLang, setSourceLang] = useState("auto");
  const [targetLang, setTargetLang] = useState("fra_Latn");
  const [inputDoc, setInputDoc] = useState(SAMPLE_MD);
  const [outputDoc, setOutputDoc] = useState("");
  const [countInfo, setCountInfo] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleTranslateDoc(e: React.FormEvent) {
    e.preventDefault();
    setLoading(true);
    setError(null);
    try {
      const endpoint =
        docType === "markdown" ? "/api/v1/doc/markdown" : "/api/v1/doc/subtitles";
      const resp = await fetch(endpoint, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          content: inputDoc,
          source_lang: sourceLang === "auto" ? null : sourceLang,
          target_lang: targetLang,
          style: "technical",
          glossary,
          protected_brands: protectedBrands,
        }),
      });
      const body = await resp.json();
      if (!resp.ok) throw new Error(body?.message || `HTTP ${resp.status}`);
      if (docType === "markdown") {
        setOutputDoc(body.translated_markdown);
        setCountInfo(`Translated ${body.translated_blocks} prose/heading blocks; code fences preserved.`);
      } else {
        setOutputDoc(body.translated_subtitles);
        setCountInfo(`Translated ${body.translated_cues} subtitle cues; timecodes preserved.`);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : "Document translation failed");
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="panel">
      <div className="panel-head">
        <div>
          <h2>Document & Subtitle Studio (Structure-Preserving)</h2>
          <p className="muted">
            Translates Markdown prose/headings while locking code fences and frontmatter, or translates
            SRT/WebVTT cues while locking millisecond timecodes.
          </p>
        </div>
        <div className="export-row">
          <button
            type="button"
            className="btn-secondary"
            onClick={() => {
              setDocType("markdown");
              setInputDoc(SAMPLE_MD);
            }}
          >
            Load Markdown Sample
          </button>
          <button
            type="button"
            className="btn-secondary"
            onClick={() => {
              setDocType("subtitles");
              setInputDoc(SAMPLE_SRT);
            }}
          >
            Load SRT Sample
          </button>
        </div>
      </div>

      <form onSubmit={handleTranslateDoc}>
        <div className="controls-row">
          <label>
            Document Format
            <select
              value={docType}
              onChange={(e) => setDocType(e.target.value as "markdown" | "subtitles")}
            >
              <option value="markdown">Markdown (.md)</option>
              <option value="subtitles">Subtitles (.srt / .vtt)</option>
            </select>
          </label>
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

        <div className="compare-grid">
          <label className="text-block-label">
            Source Document
            <textarea rows={10} value={inputDoc} onChange={(e) => setInputDoc(e.target.value)} />
          </label>
          <label className="text-block-label">
            Translated Output (Structure Intact)
            <textarea rows={10} readOnly value={outputDoc} placeholder="Translated output will appear here..." />
          </label>
        </div>

        <div className="action-bar">
          <span className="muted">
            {countInfo}
            {docType === "subtitles" ? ` (Parsed ${parseClientSrt(inputDoc).length} cues)` : ""}
          </span>
          <div className="export-row">
            {outputDoc && (
              <button
                type="button"
                className="btn-secondary"
                onClick={() =>
                  downloadTextBlob(
                    docType === "markdown" ? "translated.md" : "translated.srt",
                    outputDoc
                  )
                }
              >
                Download Output
              </button>
            )}
            <button type="submit" className="btn-primary" disabled={loading}>
              {loading ? "Translating Document..." : "Translate Document"}
            </button>
          </div>
        </div>
      </form>

      {error && <div className="alert-error">{error}</div>}
    </div>
  );
};
