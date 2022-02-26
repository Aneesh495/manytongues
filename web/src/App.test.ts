import { describe, expect, it } from "vitest";
import { exportUrl } from "./api";
import { computeClientWordDiff } from "./utils/diff";
import { formatConfidencePct } from "./utils/formatting";
import { getLocaleFormatSpec, previewLocalizedDigits } from "./utils/icu_rules";
import { parseClientSrt } from "./utils/parsers";
import { getScriptDirection } from "./utils/rtl";
import { buildClientTmxDocument, buildXliff12Document } from "./utils/tmx_export";
import { computeClientTerOps } from "./utils/ter_diff";

describe("ManyTongues web client helpers", () => {
  it("constructs provenance export URLs for all supported formats", () => {
    expect(exportUrl("req-123", "jsonl")).toBe("/api/v1/export/req-123?format=jsonl");
    expect(exportUrl("req-123", "tmx")).toBe("/api/v1/export/req-123?format=tmx");
    expect(exportUrl("req-123", "tsv")).toBe("/api/v1/export/req-123?format=tsv");
    expect(exportUrl("req-123", "markdown")).toBe("/api/v1/export/req-123?format=markdown");
  });

  it("computes word diffs, script direction, and confidence formatting", () => {
    const ops = computeClientWordDiff("hello slow world", "hello fast world");
    expect(ops.some((o) => o.kind === "delete" && o.text === "slow")).toBe(true);
    expect(ops.some((o) => o.kind === "insert" && o.text === "fast")).toBe(true);
    expect(getScriptDirection("Arab")).toBe("rtl");
    expect(getScriptDirection("Deva")).toBe("ltr");
    expect(formatConfidencePct(0.864)).toBe("86.4%");
  });

  it("localizes digits per ICU spec, parses SRT cues, and generates XLIFF/TMX XML", () => {
    expect(getLocaleFormatSpec("fra_Latn").spaceBeforeDoublePunct).toBe(true);
    expect(previewLocalizedDigits("42 shards", "arb_Arab")).toBe("٤٢ shards");

    const cues = parseClientSrt("1\n00:00:01,000 --> 00:00:03,000\nLatency 34.5%\n");
    expect(cues.length).toBe(1);
    expect(cues[0].text).toBe("Latency 34.5%");

    const mockResult = {
      request_id: "req-xml-1",
      detected_source_lang: "eng_Latn",
      source_detection_confidence: 0.99,
      target_lang: "fra_Latn",
      status: "validated_direct",
      confidence: 0.91,
      translation: "Bonjour <NovaCore>",
      transliteration: null,
      route: {
        hops: ["eng_Latn", "fra_Latn"],
        mode_used: "direct",
        is_pivot: false,
        pivot_language: null,
        status: "validated_direct",
        rationale: "Direct pair",
      },
      pivot_comparison: null,
      segments: [
        {
          index: 0,
          source_text: "Hello & <NovaCore>",
          target_text: "Bonjour & <NovaCore>",
          source_spans: [],
          placeholders: [],
          glossary_checks: [],
          confidence: 0.91,
        },
      ],
      warnings: [],
      metrics: {
        latency_ms: 8.2,
        source_tokens: 4,
        target_tokens: 4,
        placeholders_expected: 0,
        placeholders_preserved: 0,
        glossary_terms_matched: 0,
      },
      provenance: {
        schema_version: "manytongues.prov.v1",
        source_revision: "HEAD",
        model_id: "seed17",
        model_sha256: "abc",
        vocab_sha256: "def",
        corpus_licenses: ["CC-BY-2.0-FR"],
        created_at: "2026-12-27T00:00:00Z",
        revisions: [],
      },
    } as const;

    const xliff = buildXliff12Document(mockResult as never);
    expect(xliff).toContain("<xliff version=\"1.2\"");
    expect(xliff).toContain("&amp; &lt;NovaCore&gt;");

    const tmx = buildClientTmxDocument(mockResult as never);
    expect(tmx).toContain("<tmx version=\"1.4\">");
    expect(tmx).toContain("tuid=\"req-xml-1-0\"");

    const terRes = computeClientTerOps("hello fast blue world", "hello fast red world");
    expect(terRes.ops.some((o) => o.kind === "sub" && o.hypToken === "blue")).toBe(true);
    expect(terRes.ter).toBeGreaterThan(0);
  });
});
