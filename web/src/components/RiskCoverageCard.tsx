import React from "react";

interface RiskPoint {
  coverage: number;
  meanChrF: number;
  minConf: number;
}

const DEFAULT_POINTS: RiskPoint[] = [
  { coverage: 1.0, meanChrF: 48.2, minConf: 0.18 },
  { coverage: 0.85, meanChrF: 51.4, minConf: 0.48 },
  { coverage: 0.70, meanChrF: 54.1, minConf: 0.64 },
  { coverage: 0.50, meanChrF: 57.6, minConf: 0.78 },
  { coverage: 0.30, meanChrF: 61.2, minConf: 0.86 },
];

interface Props {
  points?: RiskPoint[];
}

export const RiskCoverageCard: React.FC<Props> = ({ points = DEFAULT_POINTS }) => {
  const poly = points
    .map((pt) => {
      const x = 42 + pt.coverage * 260;
      const y = 175 - ((pt.meanChrF - 35) / 35) * 140;
      return `${x.toFixed(1)},${Math.max(20, Math.min(170, y)).toFixed(1)}`;
    })
    .join(" ");

  return (
    <div className="output-card" style={{ marginTop: "1rem" }}>
      <h3>Selective Abstention Risk-Coverage Tradeoff</h3>
      <p className="muted">
        Demonstrates chrF++ gain as lowest-confidence predictions fall below confidence gates.
      </p>
      <svg viewBox="0 0 340 205" style={{ width: "100%", height: "auto" }}>
        <line x1="42" y1="20" x2="42" y2="175" stroke="#d9d3c7" strokeWidth="1.5" />
        <line x1="42" y1="175" x2="310" y2="175" stroke="#d9d3c7" strokeWidth="1.5" />
        <polyline fill="none" stroke="#1d6b66" strokeWidth="2.2" points={poly} />
        {points.map((pt) => {
          const x = 42 + pt.coverage * 260;
          const y = Math.max(20, Math.min(170, 175 - ((pt.meanChrF - 35) / 35) * 140));
          return (
            <g key={pt.coverage}>
              <circle cx={x} cy={y} r="4" fill="#b8532a" />
              <text x={x - 16} y={y - 7} fontSize="9.5" fill="#171a21">
                {pt.meanChrF.toFixed(1)}
              </text>
            </g>
          );
        })}
        <text x="176" y="196" textAnchor="middle" fontSize="10" fill="#5a606d">
          Retained Coverage Fraction (30% -&gt; 100%)
        </text>
      </svg>
    </div>
  );
};
