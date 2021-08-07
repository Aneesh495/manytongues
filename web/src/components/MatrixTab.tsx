import React, { useState } from "react";
import type { CapabilityMatrix, RouteStatus } from "../types";

interface Props {
  matrix: CapabilityMatrix | null;
}

export const MatrixTab: React.FC<Props> = ({ matrix }) => {
  const [filterStatus, setFilterStatus] = useState<string>("all");

  if (!matrix) {
    return <div className="panel">Loading capability matrix...</div>;
  }

  const cells = matrix.cells.filter((c) =>
    filterStatus === "all" ? true : c.status === (filterStatus as RouteStatus)
  );

  return (
    <div className="panel">
      <div className="panel-head">
        <div>
          <h2>Language Direction & Script Coverage Matrix</h2>
          <p className="muted">
            Model: <code>{matrix.model_id}</code> | Languages: {matrix.languages.length} | Scripts:{" "}
            {matrix.scripts.join(", ")} | Directions: {matrix.cells.length}
          </p>
        </div>
        <select value={filterStatus} onChange={(e) => setFilterStatus(e.target.value)}>
          <option value="all">All statuses ({matrix.cells.length})</option>
          {Object.entries(matrix.summary).map(([k, v]) => (
            <option key={k} value={k.toLowerCase()}>
              {k} ({v})
            </option>
          ))}
          <option value="validated_direct">validated_direct</option>
          <option value="validated_pivot">validated_pivot</option>
          <option value="pivot_degraded">pivot_degraded</option>
          <option value="unvalidated_preview">unvalidated_preview</option>
          <option value="unsupported">unsupported</option>
        </select>
      </div>

      <table className="data-table">
        <thead>
          <tr>
            <th>Source</th>
            <th>Target</th>
            <th>Status</th>
            <th>Route Hops</th>
            <th>Train Pairs</th>
            <th>Eval Sent</th>
            <th>BLEU-4</th>
            <th>chrF++</th>
            <th>Notes</th>
          </tr>
        </thead>
        <tbody>
          {cells.slice(0, 120).map((c) => (
            <tr key={`${c.source}-${c.target}`}>
              <td><code>{c.source}</code></td>
              <td><code>{c.target}</code></td>
              <td><span className={`badge badge-${c.status}`}>{c.status}</span></td>
              <td><code>{c.hops.join(" -> ")}</code></td>
              <td>{c.train_pairs.toLocaleString()}</td>
              <td>{c.eval_sentences}</td>
              <td>{c.bleu !== null ? c.bleu.toFixed(2) : "-"}</td>
              <td>{c.chrf !== null ? c.chrf.toFixed(2) : "-"}</td>
              <td className="muted">{c.notes}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};
