import React, { useState } from "react";
import { translateText } from "../api";
import type { GlossaryRule } from "../types";

interface ProbeRunResult {
  id: string;
  label: string;
  status: string;
  confidence: number;
  latencyMs: number;
  placeholdersOk: boolean;
  outputPreview: string;
}

const PROBE_SUITE = [
  {
    id: "PROBE-LATN",
    label: "EN -> FR (Code-Switch + Brand + Number)",
    source_lang: "eng_Latn",
    target_lang: "fra_Latn",
    text: "NovaCore v2.4 reduces inference latency by 34.5% across 12 shards.",
  },
  {
    id: "PROBE-CYRL",
    label: "EN -> RU (Cyrillic Tech + Quantities)",
    source_lang: "eng_Latn",
    target_lang: "rus_Cyrl",
    text: "Node-07 completed 1024 checkpoints in 19 ms.",
  },
  {
    id: "PROBE-ARAB",
    label: "EN -> AR (RTL Bidi + Email + Date)",
    source_lang: "eng_Latn",
    target_lang: "arb_Arab",
    text: "Contact ops@novacore.io before 2026-12-31 for SLA tiers.",
  },
  {
    id: "PROBE-DEVA",
    label: "EN -> HI (Devanagari Currency + Units)",
    source_lang: "eng_Latn",
    target_lang: "hin_Deva",
    text: "Enterprise tier costs €490 for 12 shards.",
  },
  {
    id: "PROBE-GREK",
    label: "EN -> EL (Greek Metrics Transfer)",
    source_lang: "eng_Latn",
    target_lang: "ell_Grek",
    text: "Throughput improved 2.4x across 8 workers.",
  },
  {
    id: "PROBE-UNSEEN",
    label: "EN -> UR (Reserved Unseen Safety Gate <= 0.45)",
    source_lang: "eng_Latn",
    target_lang: "urd_Arab",
    text: "Latency dropped by 15% across 4 nodes.",
  },
];

interface Props {
  glossary: GlossaryRule[];
  protectedBrands: string[];
}

export const ProbeBenchmarkTab: React.FC<Props> = ({ glossary, protectedBrands }) => {
  const [running, setRunning] = useState(false);
  const [results, setResults] = useState<ProbeRunResult[]>([]);
  const [error, setError] = useState<string | null>(null);

  async function runSuite() {
    setRunning(true);
    setError(null);
    const out: ProbeRunResult[] = [];
    try {
      for (const probe of PROBE_SUITE) {
        const res = await translateText({
          text: probe.text,
          source_lang: probe.source_lang,
          target_lang: probe.target_lang,
          style: "technical",
          domain: "product_note",
          route_mode: "auto",
          glossary,
          protected_brands: protectedBrands,
          carryover_context: [],
        });
        out.push({
          id: probe.id,
          label: probe.label,
          status: res.status,
          confidence: res.confidence,
          latencyMs: res.metrics.latency_ms,
          placeholdersOk:
            res.metrics.placeholders_preserved === res.metrics.placeholders_expected,
          outputPreview: res.translation,
        });
      }
      setResults(out);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Probe execution failed");
    } finally {
      setRunning(false);
    }
  }

  return (
    <div className="panel">
      <div className="panel-head">
        <div>
          <h2>Live Multi-Script Benchmark & Safety Probe Suite</h2>
          <p className="muted">
            Executes 6 live end-to-end translation requests spanning Latn, Cyrl, Arab (RTL),
            Deva, Grek, and reserved unseen urd_Arab safety ceilings.
          </p>
        </div>
        <button type="button" className="btn-primary" onClick={runSuite} disabled={running}>
          {running ? "Running 6 Probes..." : "Run Multi-Script Probe Suite"}
        </button>
      </div>

      {error && <div className="alert-error">{error}</div>}

      {results.length > 0 && (
        <table className="data-table">
          <thead>
            <tr>
              <th>Probe</th>
              <th>Status</th>
              <th>Confidence</th>
              <th>Latency</th>
              <th>Placeholders</th>
              <th>Rendered Target</th>
            </tr>
          </thead>
          <tbody>
            {results.map((r) => (
              <tr key={r.id}>
                <td>
                  <strong>{r.id}</strong>
                  <div className="muted">{r.label}</div>
                </td>
                <td><code>{r.status}</code></td>
                <td>{(r.confidence * 100).toFixed(1)}%</td>
                <td>{r.latencyMs.toFixed(1)} ms</td>
                <td>{r.placeholdersOk ? "Preserved" : "Mismatch"}</td>
                <td dir="auto">{r.outputPreview}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </div>
  );
};
