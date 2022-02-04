import React, { useState } from "react";
import { getLocaleFormatSpec, previewLocalizedDigits } from "../utils/icu_rules";

interface SpanItem {
  text: string;
  kind: string;
  script: string;
}

interface BidiRunItem {
  text: string;
  direction: string;
  level: number;
}

interface ConfusableItem {
  token: string;
  skeleton: string;
  reason: string;
}

interface ScriptInspectResult {
  nfc: string;
  nfkc: string;
  dominant_script: string;
  has_code_switch: boolean;
  has_rtl: boolean;
  script_counts: Record<string, number>;
  spans: SpanItem[];
  bidi_runs: BidiRunItem[];
  confusables: ConfusableItem[];
  transliterated_latin: string;
}

export const ScriptLabTab: React.FC<{ protectedBrands: string[] }> = ({ protectedBrands }) => {
  const [sample, setSample] = useState(
    "Deploy NоvaCore v2.4 across Αθήνα, Москва, दिल्ली (परिवर्तनशील नहीं), and مرحبا 2026!"
  );
  const [previewLocale, setPreviewLocale] = useState("arb_Arab");
  const [result, setResult] = useState<ScriptInspectResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const icuSpec = getLocaleFormatSpec(previewLocale);

  async function inspect() {
    setError(null);
    try {
      const resp = await fetch("/api/v1/inspect-script", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({ text: sample, protected_brands: protectedBrands }),
      });
      const body = await resp.json();
      if (!resp.ok) throw new Error(body?.message || `HTTP ${resp.status}`);
      setResult(body as ScriptInspectResult);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Script inspection failed");
    }
  }

  return (
    <div className="panel">
      <div className="panel-head">
        <div>
          <h2>Script, Bidi, Normalization & Homoglyph Lab</h2>
          <p className="muted">
            Inspect UAX #15 normalization, UAX #9 directional runs, code-switch span segmentation,
            cross-script confusables, and ISO-style romanization.
          </p>
        </div>
        <button type="button" className="btn-primary" onClick={inspect}>
          Inspect Text
        </button>
      </div>

      <label className="text-block-label">
        Multi-Script Input
        <textarea dir="auto" rows={3} value={sample} onChange={(e) => setSample(e.target.value)} />
      </label>

      {error && <div className="alert-error">{error}</div>}

      {result && (
        <div className="compare-grid">
          <div className="output-card">
            <h3>Normalization & Transliteration</h3>
            <p>
              <strong>Dominant Script:</strong> <code>{result.dominant_script}</code> |{" "}
              <strong>Code-Switch:</strong> {result.has_code_switch ? "Yes" : "No"} |{" "}
              <strong>RTL Present:</strong> {result.has_rtl ? "Yes" : "No"}
            </p>
            <p><strong>NFC:</strong> <span dir="auto">{result.nfc}</span></p>
            <p><strong>NFKC:</strong> <span dir="auto">{result.nfkc}</span></p>
            <p><strong>Romanized Sidecar:</strong> <code>{result.transliterated_latin}</code></p>

            <h4>Script Distribution</h4>
            <div className="pill-row">
              {Object.entries(result.script_counts).map(([sc, cnt]) => (
                <span key={sc} className="pill">
                  {sc}: {cnt} chars
                </span>
              ))}
            </div>
          </div>

          <div className="output-card">
            <h3>Code-Switch Spans & Bidi Runs</h3>
            <div className="pill-row">
              {result.spans.map((sp, i) => (
                <span key={i} className="pill">
                  <code>{sp.kind}</code> ({sp.script}): {sp.text}
                </span>
              ))}
            </div>
            <h4>Directional Runs</h4>
            <ul>
              {result.bidi_runs.map((r, i) => (
                <li key={i}>
                  <code>L{r.level} {r.direction}</code>: <span dir="auto">{r.text}</span>
                </li>
              ))}
            </ul>
            {result.confusables.length > 0 && (
              <div className="alert-warn">
                <strong>Confusable / Homoglyph Alerts:</strong>
                <ul>
                  {result.confusables.map((c, idx) => (
                    <li key={idx}>
                      <code>{c.token}</code> (skeleton <code>{c.skeleton}</code>): {c.reason}
                    </li>
                  ))}
                </ul>
              </div>
            )}
          </div>
        </div>
      )}

      <div className="output-card" style={{ marginTop: "1rem" }}>
        <div className="panel-head">
          <h3>ICU Orthography & Native Digit Rule Preview</h3>
          <select value={previewLocale} onChange={(e) => setPreviewLocale(e.target.value)}>
            <option value="eng_Latn">eng_Latn (English)</option>
            <option value="fra_Latn">fra_Latn (French)</option>
            <option value="spa_Latn">spa_Latn (Spanish)</option>
            <option value="deu_Latn">deu_Latn (German)</option>
            <option value="arb_Arab">arb_Arab (Arabic)</option>
            <option value="hin_Deva">hin_Deva (Hindi)</option>
          </select>
        </div>
        <p className="muted">
          Quotes: <code>{icuSpec.openQuote}...{icuSpec.closeQuote}</code> | Decimal:{" "}
          <code>{icuSpec.decimalSeparator}</code> | Native numerals sample:{" "}
          <span dir="auto">{previewLocalizedDigits(sample, previewLocale)}</span>
        </p>
      </div>
    </div>
  );
};
