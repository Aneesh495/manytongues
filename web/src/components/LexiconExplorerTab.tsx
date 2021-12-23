import React, { useState } from "react";

interface FalseFriendEntry {
  pair: string;
  source: string;
  trap: string;
  intended: string;
}

const FALSE_FRIENDS_CATALOG: FalseFriendEntry[] = [
  { pair: "eng_Latn -> spa_Latn", source: "actually", trap: "actualmente", intended: "de hecho / en realidad" },
  { pair: "eng_Latn -> spa_Latn", source: "embarrassed", trap: "embarazada", intended: "avergonzado" },
  { pair: "eng_Latn -> spa_Latn", source: "library", trap: "librería", intended: "biblioteca" },
  { pair: "eng_Latn -> fra_Latn", source: "attend", trap: "attendre", intended: "assister à" },
  { pair: "eng_Latn -> fra_Latn", source: "library", trap: "librairie", intended: "bibliothèque" },
  { pair: "eng_Latn -> deu_Latn", source: "gift", trap: "Gift", intended: "Geschenk" },
  { pair: "eng_Latn -> deu_Latn", source: "become", trap: "bekommen", intended: "werden" },
  { pair: "eng_Latn -> por_Latn", source: "pretend", trap: "pretender", intended: "fingir" },
  { pair: "rus_Cyrl -> ukr_Cyrl", source: "неделя", trap: "неділя", intended: "тиждень" },
  { pair: "hin_Deva -> mar_Deva", source: "शिक्षा", trap: "शिक्षा", intended: "शिक्षण" },
];

export const LexiconExplorerTab: React.FC = () => {
  const [query, setQuery] = useState("");
  const filtered = FALSE_FRIENDS_CATALOG.filter(
    (e) =>
      e.pair.toLowerCase().includes(query.toLowerCase()) ||
      e.source.toLowerCase().includes(query.toLowerCase()) ||
      e.trap.toLowerCase().includes(query.toLowerCase())
  );

  return (
    <div className="panel">
      <div className="panel-head">
        <div>
          <h2>Bilingual Lexicon & False-Friend Trap Explorer</h2>
          <p className="muted">
            Curated cognate false-friend guardrails and IBM Model 1 lexical verification targets.
          </p>
        </div>
        <input
          type="text"
          placeholder="Filter pair or word..."
          value={query}
          onChange={(e) => setQuery(e.target.value)}
        />
      </div>

      <table className="data-table">
        <thead>
          <tr>
            <th>Language Pair</th>
            <th>Source Term</th>
            <th>Deceptive Cognate Trap</th>
            <th>Intended Target Gloss</th>
          </tr>
        </thead>
        <tbody>
          {filtered.map((item, idx) => (
            <tr key={idx}>
              <td><code>{item.pair}</code></td>
              <td><strong>{item.source}</strong></td>
              <td><span className="pill pill-bad">{item.trap}</span></td>
              <td><span className="pill pill-ok">{item.intended}</span></td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
};
