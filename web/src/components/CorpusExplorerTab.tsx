import React from "react";
import type { LanguageDescriptor } from "../types";
import { formatDirectionLabel } from "../utils/rtl";

interface Props {
  languages: LanguageDescriptor[];
}

export const CorpusExplorerTab: React.FC<Props> = ({ languages }) => {
  const active = languages.filter((l) => l.enabled_for_training);
  const reserved = languages.filter((l) => !l.enabled_for_training);

  return (
    <div className="panel">
      <h2>Language Trajectories, Scripts & Licensed Corpus Policy</h2>
      <p className="muted">
        Active launch coverage spans {active.length} languages across 5 writing systems, with{" "}
        {reserved.length} reserved unseen trajectories held out strictly for zero-shot / refusal verification.
      </p>

      <h3>Registered Language & Script Trajectories</h3>
      <table className="data-table">
        <thead>
          <tr>
            <th>Canonical ID</th>
            <th>Language</th>
            <th>Native Name</th>
            <th>Family</th>
            <th>Direction</th>
            <th>Trajectory</th>
            <th>Hub Pivot</th>
          </tr>
        </thead>
        <tbody>
          {languages.map((l) => (
            <tr key={l.id}>
              <td><code>{l.id}</code></td>
              <td>{l.name}</td>
              <td dir="auto">{l.native_name}</td>
              <td>{l.family}</td>
              <td><code>{formatDirectionLabel(l.id)}</code></td>
              <td>
                <span className={`badge ${l.enabled_for_training ? "badge-validated_direct" : "badge-unsupported"}`}>
                  {l.trajectory}
                </span>
              </td>
              <td><code>{l.hub_pivot || "hub"}</code></td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};
