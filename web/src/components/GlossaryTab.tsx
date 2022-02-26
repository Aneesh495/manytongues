import React, { useState } from "react";
import { parseGlossaryContent } from "../api";
import { GlossaryValidatorCard } from "./GlossaryValidatorCard";
import type { GlossaryRule } from "../types";

interface Props {
  glossary: GlossaryRule[];
  onChange: (rules: GlossaryRule[]) => void;
}

export const GlossaryTab: React.FC<Props> = ({ glossary, onChange }) => {
  const [rawImport, setRawImport] = useState(
    "source_term\ttarget_term\tsource_lang\ttarget_lang\tprotected_brand\nlatency budget\tbudget de latence\teng_Latn\tfra_Latn\tfalse\nshards\tpartitions\teng_Latn\tfra_Latn\tfalse\nNovaCore\tNovaCore\t\t\ttrue"
  );
  const [srcTerm, setSrcTerm] = useState("");
  const [tgtTerm, setTgtTerm] = useState("");
  const [isBrand, setIsBrand] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function handleParseImport() {
    setError(null);
    try {
      const rules = await parseGlossaryContent(rawImport);
      onChange(rules);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Failed to parse glossary");
    }
  }

  function handleFileUpload(e: React.ChangeEvent<HTMLInputElement>) {
    const file = e.target.files?.[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      if (typeof reader.result === "string") {
        setRawImport(reader.result);
      }
    };
    reader.readAsText(file);
  }

  function addManualRule(e: React.FormEvent) {
    e.preventDefault();
    if (!srcTerm.trim() || !tgtTerm.trim()) return;
    onChange([
      ...glossary,
      {
        id: `manual_${Date.now()}`,
        source_term: srcTerm.trim(),
        target_term: tgtTerm.trim(),
        case_sensitive: isBrand,
        protected_brand: isBrand,
      },
    ]);
    setSrcTerm("");
    setTgtTerm("");
  }

  return (
    <div className="panel">
      <div className="panel-head">
        <h2>Glossary & Jargon File Manager</h2>
        <input type="file" accept=".csv,.tsv,.json,.txt" onChange={handleFileUpload} />
      </div>

      <p className="muted">
        Import CSV, TSV, or JSON terminology constraints and protected brand rules. Matching source
        phrases are bound to reversible term slots during decoding and verified post-decode.
      </p>

      <GlossaryValidatorCard glossary={glossary} />

      <div className="glossary-split">
        <div>
          <label className="text-block-label">
            Jargon File Content (TSV / CSV / JSON)
            <textarea
              rows={8}
              value={rawImport}
              onChange={(e) => setRawImport(e.target.value)}
            />
          </label>
          <button type="button" className="btn-primary" onClick={handleParseImport}>
            Parse & Load Jargon Rules
          </button>
          {error && <div className="alert-error">{error}</div>}
        </div>

        <form onSubmit={addManualRule} className="manual-form">
          <h3>Add Rule</h3>
          <label>
            Source term
            <input value={srcTerm} onChange={(e) => setSrcTerm(e.target.value)} />
          </label>
          <label>
            Target term
            <input value={tgtTerm} onChange={(e) => setTgtTerm(e.target.value)} />
          </label>
          <label className="inline-check">
            <input
              type="checkbox"
              checked={isBrand}
              onChange={(e) => setIsBrand(e.target.checked)}
            />
            Protected brand (case-sensitive)
          </label>
          <button type="submit" className="btn-secondary">
            Append Rule
          </button>
        </form>
      </div>

      <h3>Active Rules ({glossary.length})</h3>
      <table className="data-table">
        <thead>
          <tr>
            <th>ID</th>
            <th>Source Term</th>
            <th>Target Term</th>
            <th>Pair Scope</th>
            <th>Protected</th>
            <th></th>
          </tr>
        </thead>
        <tbody>
          {glossary.map((r) => (
            <tr key={r.id}>
              <td><code>{r.id}</code></td>
              <td>{r.source_term}</td>
              <td>{r.target_term}</td>
              <td>
                {r.source_lang || "*"} -&gt; {r.target_lang || "*"}
              </td>
              <td>{r.protected_brand ? "yes" : "no"}</td>
              <td>
                <button
                  type="button"
                  className="btn-ghost"
                  onClick={() => onChange(glossary.filter((x) => x.id !== r.id))}
                >
                  Remove
                </button>
              </td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};
