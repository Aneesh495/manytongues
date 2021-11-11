import React from "react";
import type { RevisionEntry } from "../types";
import { computeClientWordDiff } from "../utils/diff";

interface Props {
  revisions: RevisionEntry[];
}

export const RevisionDiffViewer: React.FC<Props> = ({ revisions }) => {
  if (revisions.length === 0) return null;

  return (
    <div className="provenance-box">
      <h4>Audited Revision Provenance & Word Diff ({revisions.length})</h4>
      <div className="diff-list">
        {revisions.map((rev) => {
          const ops = computeClientWordDiff(rev.previous_text, rev.updated_text);
          return (
            <div key={rev.revision} className="diff-card">
              <div className="card-meta">
                <span>
                  Rev #{rev.revision} (seg #{rev.segment_index + 1}, editor{" "}
                  <code>{rev.editor}</code>)
                </span>
                <span>
                  Hash: <code>{rev.entry_sha256.slice(0, 14)}...</code>
                </span>
              </div>
              <div className="diff-tokens" dir="auto">
                {ops.map((op, i) => (
                  <span
                    key={i}
                    className={
                      op.kind === "insert"
                        ? "diff-ins"
                        : op.kind === "delete"
                        ? "diff-del"
                        : "diff-eq"
                    }
                  >
                    {op.text}{" "}
                  </span>
                ))}
              </div>
              {rev.reason && <p className="muted">Note: {rev.reason}</p>}
            </div>
          );
        })}
      </div>
    </div>
  );
};
