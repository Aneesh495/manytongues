import { describe, expect, it } from "vitest";
import { exportUrl } from "./api";
import { computeClientWordDiff } from "./utils/diff";
import { formatConfidencePct } from "./utils/formatting";
import { getScriptDirection } from "./utils/rtl";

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
});
