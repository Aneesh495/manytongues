import React, { useMemo } from "react";
import type { GlossaryRule } from "../types";

interface Props {
  glossary: GlossaryRule[];
}

/**
 * Real-time client conflict & hygiene analyzer for user terminology tables.
 */
export const GlossaryValidatorCard: React.FC<Props> = ({ glossary }) => {
  const audit = useMemo(() => {
    const seen = new Map<string, Set<string>>();
    let emptyCount = 0;
    for (const r of glossary) {
      const s = r.source_term.trim();
      const t = r.target_term.trim();
      if (!s || !t) {
        emptyCount += 1;
        continue;
      }
      const key = `${r.source_lang ?? "*"}->${r.target_lang ?? "*"}::${r.case_sensitive ? s : s.toLowerCase()}`;
      if (!seen.has(key)) seen.set(key, new Set());
      seen.get(key)!.add(t);
    }
    const conflicts: Array<{ key: string; targets: string[] }> = [];
    for (const [key, set] of seen.entries()) {
      if (set.size > 1) {
        conflicts.push({ key, targets: Array.from(set) });
      }
    }
    return { emptyCount, conflicts };
  }, [glossary]);

  return (
    <div className={audit.conflicts.length === 0 && audit.emptyCount === 0 ? "output-card" : "alert-warn"}>
      <strong>Live Glossary Consistency Check:</strong> {glossary.length} rules |{" "}
      {audit.conflicts.length} conflict(s) | {audit.emptyCount} empty term(s)
      {audit.conflicts.map((c) => (
        <div key={c.key} className="muted">
          Ambiguous rule <code>{c.key}</code> -&gt; {c.targets.join(" / ")}
        </div>
      ))}
    </div>
  );
};
