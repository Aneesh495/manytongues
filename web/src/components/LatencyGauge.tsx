import React from "react";

interface QuantileBar {
  label: string;
  ms: number;
  budgetMs: number;
}

interface Props {
  quantiles?: QuantileBar[];
}

const DEFAULT_QUANTILES: QuantileBar[] = [
  { label: "p50 (Short Segment)", ms: 14.2, budgetMs: 85.0 },
  { label: "p90 (Standard Doc)", ms: 38.6, budgetMs: 85.0 },
  { label: "p95 (Code-Switch + Glossary)", ms: 54.1, budgetMs: 85.0 },
  { label: "p99 (2-Hop Pivot Cascade)", ms: 112.4, budgetMs: 180.0 },
];

export const LatencyGauge: React.FC<Props> = ({ quantiles = DEFAULT_QUANTILES }) => {
  const maxAxis = Math.max(180, ...quantiles.map((q) => Math.max(q.ms, q.budgetMs)));

  return (
    <div className="output-card" style={{ marginTop: "1rem" }}>
      <h3>CPU Runtime Latency Quantiles vs SLA Budget</h3>
      <svg viewBox="0 0 540 165" style={{ width: "100%", height: "auto" }}>
        {quantiles.map((q, idx) => {
          const y = 20 + idx * 34;
          const barW = Math.max(4, (q.ms / maxAxis) * 260);
          const budgetX = 210 + (q.budgetMs / maxAxis) * 260;
          const over = q.ms > q.budgetMs;
          return (
            <g key={q.label}>
              <text x="6" y={y + 13} fontSize="11" fill="#171a21">
                {q.label}
              </text>
              <rect
                x="210"
                y={y}
                width={barW}
                height="18"
                rx="3"
                fill={over ? "#b8532a" : "#1d6b66"}
              />
              <line
                x1={budgetX}
                y1={y - 2}
                x2={budgetX}
                y2={y + 20}
                stroke="#171a21"
                strokeDasharray="3 3"
                strokeWidth="1.2"
              />
              <text x={Math.max(218 + barW, budgetX + 8)} y={y + 13} fontSize="10.5" fill="#171a21">
                {q.ms.toFixed(1)} ms (SLA {q.budgetMs} ms)
              </text>
            </g>
          );
        })}
      </svg>
    </div>
  );
};
