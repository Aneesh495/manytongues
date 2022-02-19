import React, { useEffect, useState } from "react";
import { fetchCapabilities, fetchHealth, fetchMatrix } from "./api";
import { BatchTab } from "./components/BatchTab";
import { CorpusExplorerTab } from "./components/CorpusExplorerTab";
import { DiagnosticsTab } from "./components/DiagnosticsTab";
import { DocumentStudioTab } from "./components/DocumentStudioTab";
import { GlossaryTab } from "./components/GlossaryTab";
import { LexiconExplorerTab } from "./components/LexiconExplorerTab";
import { MatrixTab } from "./components/MatrixTab";
import { PipelineTopologyTab } from "./components/PipelineTopologyTab";
import { ProbeBenchmarkTab } from "./components/ProbeBenchmarkTab";
import { ReviewWorksheetTab } from "./components/ReviewWorksheetTab";
import { ScriptLabTab } from "./components/ScriptLabTab";
import { SessionHistoryTab } from "./components/SessionHistoryTab";
import { WorkbenchTab } from "./components/WorkbenchTab";
import { usePersistentState } from "./hooks/usePersistentState";
import type { CapabilityMatrix, GlossaryRule, HealthPayload, LanguageDescriptor } from "./types";

type TabId =
  | "workbench"
  | "documents"
  | "glossary"
  | "lexicon"
  | "batch"
  | "matrix"
  | "topology"
  | "probes"
  | "scriptlab"
  | "corpus"
  | "review"
  | "sessions"
  | "diagnostics";

export const App: React.FC = () => {
  const [tab, setTab] = useState<TabId>("workbench");
  const [health, setHealth] = useState<HealthPayload | null>(null);
  const [languages, setLanguages] = useState<LanguageDescriptor[]>([]);
  const [matrix, setMatrix] = useState<CapabilityMatrix | null>(null);
  const [glossary, setGlossary] = usePersistentState<GlossaryRule[]>("mt_glossary_v1", [
    {
      id: "default_1",
      source_term: "latency budget",
      target_term: "budget de latence",
      source_lang: "eng_Latn",
      target_lang: "fra_Latn",
      case_sensitive: false,
      protected_brand: false,
    },
    {
      id: "default_2",
      source_term: "shards",
      target_term: "partitions",
      source_lang: "eng_Latn",
      target_lang: "fra_Latn",
      case_sensitive: false,
      protected_brand: false,
    },
  ]);
  const [protectedBrands, setProtectedBrands] = usePersistentState<string[]>(
    "mt_brands_v1",
    ["NovaCore"]
  );

  useEffect(() => {
    fetchHealth().then(setHealth).catch(() => null);
    fetchCapabilities()
      .then((c) => setLanguages(c.languages))
      .catch(() => null);
    fetchMatrix().then(setMatrix).catch(() => null);
  }, []);

  return (
    <div className="app-shell">
      <header className="top-bar">
        <div className="brand-title">
          <h1>ManyTongues</h1>
          <span className="subtitle">From-Scratch Multilingual Neural Translation</span>
        </div>
        <div className="status-strip">
          {health ? (
            <>
              <span className="pill pill-ok">
                {health.offline_only ? "Offline Runtime Verified" : "Online"}
              </span>
              <span className="pill">
                Model: <code>{health.model_id}</code>
              </span>
              <span className="pill">Vocab: {health.vocab_size}</span>
              <span className="pill">TM: {health.tm_entries}</span>
            </>
          ) : (
            <span className="pill">Connecting to runtime...</span>
          )}
        </div>
      </header>

      <nav className="tab-nav">
        {(
          [
            ["workbench", "Workbench & Compare"],
            ["documents", "Markdown & Subtitles"],
            ["glossary", "Glossary & Jargon"],
            ["lexicon", "Lexicon & Traps"],
            ["batch", "Batch Queue"],
            ["matrix", "Language Matrix"],
            ["topology", "Route Topology"],
            ["probes", "Multi-Script Probes"],
            ["scriptlab", "Script & Bidi Lab"],
            ["corpus", "Languages & Corpus"],
            ["review", "Bilingual Review"],
            ["sessions", "Sessions & Audit"],
            ["diagnostics", "Diagnostics & Taxonomy"],
          ] as [TabId, string][]
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            className={tab === id ? "nav-btn active" : "nav-btn"}
            onClick={() => setTab(id)}
          >
            {label}
          </button>
        ))}
      </nav>

      <main className="main-content">
        {tab === "workbench" && (
          <WorkbenchTab
            languages={languages}
            glossary={glossary}
            protectedBrands={protectedBrands}
            onSetBrands={setProtectedBrands}
          />
        )}
        {tab === "documents" && (
          <DocumentStudioTab
            languages={languages}
            glossary={glossary}
            protectedBrands={protectedBrands}
          />
        )}
        {tab === "glossary" && <GlossaryTab glossary={glossary} onChange={setGlossary} />}
        {tab === "lexicon" && <LexiconExplorerTab />}
        {tab === "batch" && (
          <BatchTab
            languages={languages}
            glossary={glossary}
            protectedBrands={protectedBrands}
          />
        )}
        {tab === "matrix" && <MatrixTab matrix={matrix} />}
        {tab === "topology" && <PipelineTopologyTab languages={languages} />}
        {tab === "probes" && (
          <ProbeBenchmarkTab glossary={glossary} protectedBrands={protectedBrands} />
        )}
        {tab === "scriptlab" && <ScriptLabTab protectedBrands={protectedBrands} />}
        {tab === "corpus" && <CorpusExplorerTab languages={languages} />}
        {tab === "review" && <ReviewWorksheetTab languages={languages} />}
        {tab === "sessions" && <SessionHistoryTab glossary={glossary} />}
        {tab === "diagnostics" && <DiagnosticsTab health={health} matrix={matrix} />}
      </main>
    </div>
  );
};

export default App;
