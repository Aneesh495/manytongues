import React, { useState } from "react";
import type { LanguageDescriptor } from "../types";

interface ReviewItem {
  id: string;
  pair: string;
  source: string;
  hypothesis: string;
  errorMode: string;
  rating: "natural" | "literal_acceptable" | "awkward_calque" | "mistranslated";
  notes: string;
}

const INITIAL_REVIEW_ITEMS: ReviewItem[] = [
  {
    id: "rev_1",
    pair: "deu_Latn -> fra_Latn",
    source: "NovaCore v2.4 senkt die Latenz um 34.5% auf 12 Shards.",
    hypothesis: "NovaCore v2.4 réduit la latence de 34.5% sur 12 partitions.",
    errorMode: "None (glossary + quantity intact)",
    rating: "natural",
    notes: "Direct route preserves brand, percentage, and glossary term.",
  },
  {
    id: "rev_2",
    pair: "eng_Latn -> spa_Latn",
    source: "Actually, the library API handles 1200 requests.",
    hypothesis: "Actualmente, la biblioteca API maneja 1200 solicitudes.",
    errorMode: "FalseFriend",
    rating: "mistranslated",
    notes: "False friend 'actually -> actualmente' surfaced in error taxonomy.",
  },
  {
    id: "rev_3",
    pair: "mar_Deva -> ukr_Cyrl",
    source: "नवीन आवृत्ती 2.0 मध्ये वेग 25% वाढला आहे.",
    hypothesis: "У новій версії 2.0 швидкість зросла на 25%.",
    errorMode: "LiteralVsNatural",
    rating: "literal_acceptable",
    notes: "Pivot via eng_Latn preserves 2.0 and 25% cleanly.",
  },
];

export const ReviewWorksheetTab: React.FC<{ languages: LanguageDescriptor[] }> = ({
  languages,
}) => {
  const [items, setItems] = useState<ReviewItem[]>(INITIAL_REVIEW_ITEMS);
  const [filterMode, setFilterMode] = useState("all");

  const visible = items.filter((it) =>
    filterMode === "all" ? true : it.rating === filterMode
  );

  function updateRating(id: string, rating: ReviewItem["rating"]) {
    setItems(items.map((x) => (x.id === id ? { ...x, rating } : x)));
  }

  function exportWorksheetJson() {
    const blob = new Blob([JSON.stringify(items, null, 2)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = "manytongues_bilingual_review.json";
    a.click();
    URL.revokeObjectURL(url);
  }

  return (
    <div className="panel">
      <div className="panel-head">
        <div>
          <h2>Bilingual Error Review Worksheet</h2>
          <p className="muted">
            Inspect literal vs natural errors, false friends, code-switching, and unseen scripts across{" "}
            {languages.length} registered languages.
          </p>
        </div>
        <div className="export-row">
          <select value={filterMode} onChange={(e) => setFilterMode(e.target.value)}>
            <option value="all">All ratings ({items.length})</option>
            <option value="natural">Natural</option>
            <option value="literal_acceptable">Literal Acceptable</option>
            <option value="awkward_calque">Awkward Calque</option>
            <option value="mistranslated">Mistranslated</option>
          </select>
          <button type="button" className="btn-primary" onClick={exportWorksheetJson}>
            Download Review JSON
          </button>
        </div>
      </div>

      <table className="data-table">
        <thead>
          <tr>
            <th>Pair</th>
            <th>Source</th>
            <th>Hypothesis</th>
            <th>Detected Mode</th>
            <th>Bilingual Rating</th>
            <th>Notes</th>
          </tr>
        </thead>
        <tbody>
          {visible.map((it) => (
            <tr key={it.id}>
              <td><code>{it.pair}</code></td>
              <td dir="auto">{it.source}</td>
              <td dir="auto">{it.hypothesis}</td>
              <td><code>{it.errorMode}</code></td>
              <td>
                <select
                  value={it.rating}
                  onChange={(e) => updateRating(it.id, e.target.value as ReviewItem["rating"])}
                >
                  <option value="natural">natural</option>
                  <option value="literal_acceptable">literal_acceptable</option>
                  <option value="awkward_calque">awkward_calque</option>
                  <option value="mistranslated">mistranslated</option>
                </select>
              </td>
              <td className="muted">{it.notes}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};
