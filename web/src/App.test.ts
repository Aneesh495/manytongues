import { describe, expect, it } from "vitest";
import { exportUrl } from "./api";

describe("ManyTongues web client helpers", () => {
  it("constructs provenance export URLs for all supported formats", () => {
    expect(exportUrl("req-123", "jsonl")).toBe("/api/v1/export/req-123?format=jsonl");
    expect(exportUrl("req-123", "tmx")).toBe("/api/v1/export/req-123?format=tmx");
    expect(exportUrl("req-123", "tsv")).toBe("/api/v1/export/req-123?format=tsv");
    expect(exportUrl("req-123", "markdown")).toBe("/api/v1/export/req-123?format=markdown");
  });
});
