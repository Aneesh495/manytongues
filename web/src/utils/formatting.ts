import type { RouteStatus } from "../types";

export function formatConfidencePct(conf: number): string {
  return `${(Math.max(0, Math.min(1, conf)) * 100).toFixed(1)}%`;
}

export function formatBytesCompact(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function describeRouteStatus(status: RouteStatus): string {
  switch (status) {
    case "validated_direct":
      return "Validated Direct Route";
    case "validated_pivot":
      return "Validated Hub-Pivot Route";
    case "pivot_degraded":
      return "Pivot Degraded (Compounded Uncertainty)";
    case "unvalidated_preview":
      return "Unvalidated Preview (Capped <= 45%)";
    case "abstained_low_confidence":
      return "Abstained (Low Confidence)";
    case "unsupported":
      return "Unsupported Language/Script Pair";
  }
}
