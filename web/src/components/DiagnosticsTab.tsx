import React from "react";
import { CalibrationDashboard } from "./CalibrationDashboard";
import { LatencyGauge } from "./LatencyGauge";
import { RiskCoverageCard } from "./RiskCoverageCard";
import type { CapabilityMatrix, HealthPayload } from "../types";

interface Props {
  health: HealthPayload | null;
  matrix: CapabilityMatrix | null;
}

const TAXONOMY_MODES = [
  { code: "NumberMismatch", desc: "Missing, rounded, or script-corrupted numeric quantities or units" },
  { code: "NamedEntityDrift", desc: "Altered or transliterated protected brand or proper noun" },
  { code: "FalseFriend", desc: "Cognate surface trap across closely related pairs (e.g. actually -> actualmente)" },
  { code: "CodeSwitchFailure", desc: "Foreign-script inline phrase mistranslated or dropped across span boundary" },
  { code: "ContextualAgreement", desc: "Register T-V drift (tu/vous, du/Sie) or gender/number mismatch across sentences" },
  { code: "LongContextDrop", desc: "Tail truncation on multi-clause inputs exceeding 25+ tokens" },
  { code: "UnseenScriptFallback", desc: "Input or target falls into a reserved unseen writing system" },
  { code: "IdiomLiteralism", desc: "Non-compositional idiom rendered word-for-word" },
  { code: "LiteralVsNatural", desc: "Grammatically acceptable transfer with stiff source-order calquing" },
];

export const DiagnosticsTab: React.FC<Props> = ({ health, matrix }) => {
  const summaryEntries = matrix ? Object.entries(matrix.summary) : [];
  const totalCells = matrix ? matrix.cells.length : 1;

  return (
    <div className="panel">
      <h2>Runtime Telemetry, Calibration & Error Taxonomy</h2>

      <div className="compare-grid">
        <div className="output-card">
          <h3>Artifact Checksums & Offline Verification</h3>
          {health ? (
            <ul>
              <li>Offline mode: <strong>{String(health.offline_only)}</strong></li>
              <li>Model ID: <code>{health.model_id}</code></li>
              <li>Model SHA-256: <code>{health.model_sha256.slice(0, 20)}...</code></li>
              <li>Vocab SHA-256: <code>{health.vocab_sha256.slice(0, 20)}...</code></li>
              <li>Subword Vocabulary: {health.vocab_size.toLocaleString()} pieces</li>
              <li>Registry Revision: v{health.registry_revision}</li>
              <li>TM Retrieval Index: {health.tm_entries.toLocaleString()} entries</li>
            </ul>
          ) : (
            <p className="muted">Waiting for runtime health check...</p>
          )}
        </div>

        <div className="output-card">
          <h3>Matrix Route Coverage Breakdown</h3>
          {summaryEntries.length > 0 ? (
            <svg viewBox="0 0 420 190" style={{ width: "100%", height: "auto" }}>
              {summaryEntries.map(([label, count], idx) => {
                const barW = Math.max(4, (count / Math.max(1, totalCells)) * 230);
                const y = 18 + idx * 28;
                return (
                  <g key={label}>
                    <text x="4" y={y + 13} fontSize="11" fill="#171a21">
                      {label}
                    </text>
                    <rect x="145" y={y} width={barW} height="16" rx="3" fill="#1d6b66" />
                    <text x={152 + barW} y={y + 13} fontSize="11" fill="#5a606d">
                      {count}
                    </text>
                  </g>
                );
              })}
            </svg>
          ) : (
            <p className="muted">No capability matrix loaded yet.</p>
          )}
        </div>
      </div>

      <h3>Bilingual Error Review Taxonomy</h3>
      <CalibrationDashboard />
      <LatencyGauge />
      <RiskCoverageCard />
      <table className="data-table">
        <thead>
          <tr>
            <th>Error Mode</th>
            <th>Diagnostic Definition</th>
          </tr>
        </thead>
        <tbody>
          {TAXONOMY_MODES.map((m) => (
            <tr key={m.code}>
              <td><code>{m.code}</code></td>
              <td>{m.desc}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};
