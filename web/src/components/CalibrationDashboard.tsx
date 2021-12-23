import React from "react";

interface ReliabilityPoint {
  binCenter: number;
  empiricalQuality: number;
  count: number;
}

interface BaselineBar {
  label: string;
  chrf: number;
  color: string;
}

interface Props {
  reliability?: ReliabilityPoint[];
  baselines?: BaselineBar[];
}

const DEFAULT_RELIABILITY: ReliabilityPoint[] = [
  { binCenter: 0.15, empiricalQuality: 0.18, count: 18 },
  { binCenter: 0.35, empiricalQuality: 0.33, count: 44 },
  { binCenter: 0.55, empiricalQuality: 0.54, count: 86 },
  { binCenter: 0.75, empiricalQuality: 0.73, count: 112 },
  { binCenter: 0.90, empiricalQuality: 0.87, count: 60 },
];

const DEFAULT_BASELINES: BaselineBar[] = [
  { label: "ManyTongues Multi (Seed 17)", chrf: 48.2, color: "#1d6b66" },
  { label: "ManyTongues Multi (Seed 42)", chrf: 47.9, color: "#1d6b66" },
  { label: "ManyTongues Multi (Seed 99)", chrf: 48.4, color: "#1d6b66" },
  { label: "Bilingual Baseline Avg", chrf: 44.1, color: "#b8532a" },
  { label: "Retrieval TM Baseline", chrf: 31.6, color: "#5a606d" },
];

export const CalibrationDashboard: React.FC<Props> = ({
  reliability = DEFAULT_RELIABILITY,
  baselines = DEFAULT_BASELINES,
}) => {
  const maxChrF = Math.max(60, ...baselines.map((b) => b.chrf));

  return (
    <div className="compare-grid">
      <div className="output-card">
        <h3>QE Confidence Reliability Curve</h3>
        <svg viewBox="0 0 320 220" style={{ width: "100%", height: "auto" }}>
          <line x1="40" y1="20" x2="40" y2="180" stroke="#d9d3c7" strokeWidth="1.5" />
          <line x1="40" y1="180" x2="290" y2="180" stroke="#d9d3c7" strokeWidth="1.5" />
          <line x1="40" y1="180" x2="290" y2="20" stroke="#5a606d" strokeDasharray="4 4" />
          {reliability.map((pt, idx) => {
            const x = 40 + pt.binCenter * 250;
            const y = 180 - pt.empiricalQuality * 160;
            return (
              <g key={idx}>
                <circle cx={x} cy={y} r={5} fill="#b8532a" />
                <text x={x + 6} y={y - 4} fontSize="10" fill="#171a21">
                  n={pt.count}
                </text>
              </g>
            );
          })}
          <text x="140" y="205" fontSize="11" fill="#5a606d">
            Predicted QE Confidence
          </text>
        </svg>
      </div>

      <div className="output-card">
        <h3>Model Seed & Baseline Comparison</h3>
        <svg viewBox="0 0 380 220" style={{ width: "100%", height: "auto" }}>
          {baselines.map((b, i) => {
            const y = 20 + i * 36;
            const w = (b.chrf / maxChrF) * 180;
            return (
              <g key={b.label}>
                <text x="4" y={y + 14} fontSize="10" fill="#171a21">
                  {b.label}
                </text>
                <rect x="165" y={y} width={w} height="18" rx="3" fill={b.color} />
                <text x={172 + w} y={y + 13} fontSize="10" fill="#171a21">
                  {b.chrf.toFixed(1)}
                </text>
              </g>
            );
          })}
        </svg>
      </div>
    </div>
  );
};
