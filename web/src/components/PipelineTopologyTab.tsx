import React from "react";
import type { LanguageDescriptor } from "../types";

interface Props {
  languages: LanguageDescriptor[];
}

export const PipelineTopologyTab: React.FC<Props> = ({ languages }) => {
  const scripts = Array.from(new Set(languages.map((l) => l.script)));

  return (
    <div className="panel">
      <h2>Routing Graph Topology & Writing System Coverage</h2>
      <p className="muted">
        Visualizes the hub-and-direct routing graph connecting {languages.length} registered languages
        across {scripts.length} writing systems ({scripts.join(", ")}).
      </p>

      <svg viewBox="0 0 720 340" style={{ width: "100%", height: "auto", background: "#faf9f6", borderRadius: "8px", border: "1px solid #d9d3c7" }}>
        {/* Hub node */}
        <circle cx="360" cy="170" r="38" fill="#171a21" />
        <text x="360" y="167" fontSize="11" fill="#ffffff" textAnchor="middle" fontWeight="700">
          eng_Latn
        </text>
        <text x="360" y="182" fontSize="9" fill="#d9d3c7" textAnchor="middle">
          Pivot Hub
        </text>

        {languages
          .filter((l) => l.id !== "eng_Latn")
          .map((lang, idx, arr) => {
            const angle = (2 * Math.PI * idx) / Math.max(1, arr.length);
            const rx = 250;
            const ry = 128;
            const x = 360 + rx * Math.cos(angle);
            const y = 170 + ry * Math.sin(angle);
            const isReserved = !lang.enabled_for_training;
            const strokeColor = isReserved ? "#9b1c1c" : "#1d6b66";
            const fillColor = isReserved ? "#fde8e8" : "#e6f4f1";
            return (
              <g key={lang.id}>
                <line
                  x1="360"
                  y1="170"
                  x2={x}
                  y2={y}
                  stroke={isReserved ? "#e0a0a0" : "#99d3c8"}
                  strokeDasharray={isReserved ? "4 4" : undefined}
                  strokeWidth="1.5"
                />
                <rect
                  x={x - 42}
                  y={y - 14}
                  width="84"
                  height="28"
                  rx="6"
                  fill={fillColor}
                  stroke={strokeColor}
                  strokeWidth="1.2"
                />
                <text x={x} y={y + 4} fontSize="10" fill="#171a21" textAnchor="middle" fontWeight="600">
                  {lang.id}
                </text>
              </g>
            );
          })}
      </svg>
    </div>
  );
};
