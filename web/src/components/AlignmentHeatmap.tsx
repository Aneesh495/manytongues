import React, { useState } from "react";
import type { AlignedSegment } from "../types";

interface Props {
  segment: AlignedSegment;
}

/**
 * Interactive SVG span & token alignment matrix comparing source spans/tokens
 * against target tokens for a single aligned segment.
 */
export const AlignmentHeatmap: React.FC<Props> = ({ segment }) => {
  const [hovered, setHovered] = useState<{ s: number; t: number; score: number } | null>(null);

  const srcTokens = segment.source_text.trim().split(/\s+/).slice(0, 14);
  const tgtTokens = segment.target_text.trim().split(/\s+/).slice(0, 14);

  if (srcTokens.length === 0 || tgtTokens.length === 0) {
    return null;
  }

  // Deterministic lexical/positional affinity weights for interactive span visualization
  const cellW = 28;
  const cellH = 24;
  const leftPad = 110;
  const topPad = 70;
  const svgW = leftPad + srcTokens.length * cellW + 20;
  const svgH = topPad + tgtTokens.length * cellH + 20;

  function affinity(si: number, ti: number): number {
    const sw = srcTokens[si].toLowerCase().replace(/[^a-z0-9\u0400-\u097f]/g, "");
    const tw = tgtTokens[ti].toLowerCase().replace(/[^a-z0-9\u0400-\u097f]/g, "");
    if (sw && tw && (sw === tw || sw.includes(tw) || tw.includes(sw))) {
      return 0.96;
    }
    const relS = si / Math.max(1, srcTokens.length - 1);
    const relT = ti / Math.max(1, tgtTokens.length - 1);
    return Math.max(0.06, Math.exp(-Math.pow((relS - relT) * 3.2, 2)));
  }

  return (
    <div className="heatmap-wrap">
      <div className="seg-head">
        <span>Span & Token Alignment View (Segment #{segment.index + 1})</span>
        {hovered && (
          <span className="muted">
            <code>{srcTokens[hovered.s]}</code> -&gt; <code>{tgtTokens[hovered.t]}</code> (weight{" "}
            {hovered.score.toFixed(2)})
          </span>
        )}
      </div>
      <svg viewBox={`0 0 ${svgW} ${svgH}`} style={{ width: "100%", maxWidth: `${svgW}px`, height: "auto" }}>
        {srcTokens.map((tok, si) => (
          <text
            key={`s-${si}`}
            x={leftPad + si * cellW + cellW / 2}
            y={topPad - 8}
            fontSize="10"
            textAnchor="start"
            transform={`rotate(-35 ${leftPad + si * cellW + cellW / 2} ${topPad - 8})`}
            fill="#171a21"
          >
            {tok.slice(0, 10)}
          </text>
        ))}

        {tgtTokens.map((tok, ti) => (
          <g key={`row-${ti}`}>
            <text
              x={leftPad - 8}
              y={topPad + ti * cellH + 16}
              fontSize="10"
              textAnchor="end"
              fill="#171a21"
            >
              {tok.slice(0, 13)}
            </text>
            {srcTokens.map((_, si) => {
              const sc = affinity(si, ti);
              const alpha = Math.min(0.95, Math.max(0.08, sc));
              return (
                <rect
                  key={`c-${ti}-${si}`}
                  x={leftPad + si * cellW + 1}
                  y={topPad + ti * cellH + 1}
                  width={cellW - 2}
                  height={cellH - 2}
                  rx="3"
                  fill={`rgba(29, 107, 102, ${alpha.toFixed(2)})`}
                  onMouseEnter={() => setHovered({ s: si, t: ti, score: sc })}
                />
              );
            })}
          </g>
        ))}
      </svg>
    </div>
  );
};
