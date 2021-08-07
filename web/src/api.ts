import type {
  BatchJobRecord,
  CapabilitiesPayload,
  CapabilityMatrix,
  ExportFormat,
  GlossaryRule,
  HealthPayload,
  TranslationRequest,
  TranslationResult,
} from "./types";

async function jsonRequest<T>(url: string, init?: RequestInit): Promise<T> {
  const resp = await fetch(url, {
    headers: { "Content-Type": "application/json" },
    ...init,
  });
  const body = await resp.json();
  if (!resp.ok) {
    const msg = body?.message || `HTTP ${resp.status}`;
    throw new Error(msg);
  }
  return body as T;
}

export function fetchHealth(): Promise<HealthPayload> {
  return jsonRequest("/api/v1/health");
}

export function fetchCapabilities(): Promise<CapabilitiesPayload> {
  return jsonRequest("/api/v1/capabilities");
}

export function fetchMatrix(): Promise<CapabilityMatrix> {
  return jsonRequest("/api/v1/matrix");
}

export function detectSourceLanguage(text: string): Promise<{
  detected_language: string;
  confidence: number;
  script: string;
  is_code_switched: boolean;
}> {
  return jsonRequest("/api/v1/detect", {
    method: "POST",
    body: JSON.stringify({ text }),
  });
}

export function translateText(req: TranslationRequest): Promise<TranslationResult> {
  return jsonRequest("/api/v1/translate", {
    method: "POST",
    body: JSON.stringify(req),
  });
}

export async function translateStream(
  req: TranslationRequest,
  onDelta: (textSoFar: string, step: number) => void
): Promise<TranslationResult> {
  const resp = await fetch("/api/v1/translate/stream", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(req),
  });
  if (!resp.ok || !resp.body) {
    throw new Error(`Stream request failed (${resp.status})`);
  }

  const reader = resp.body.getReader();
  const decoder = new TextDecoder();
  let buf = "";
  let finalResult: TranslationResult | null = null;

  while (true) {
    const { done, value } = await reader.read();
    if (done) break;
    buf += decoder.decode(value, { stream: true });
    const frames = buf.split("\n\n");
    buf = frames.pop() ?? "";
    for (const frame of frames) {
      const lines = frame.split("\n");
      let ev = "message";
      let data = "";
      for (const l of lines) {
        if (l.startsWith("event:")) ev = l.slice(6).trim();
        if (l.startsWith("data:")) data += l.slice(5).trim();
      }
      if (!data) continue;
      const parsed = JSON.parse(data);
      if (ev === "delta") {
        onDelta(parsed.text_so_far, parsed.step);
      } else if (ev === "complete") {
        finalResult = parsed as TranslationResult;
      } else if (ev === "error") {
        throw new Error(parsed.message || "Streaming translation error");
      }
    }
  }
  if (!finalResult) {
    throw new Error("Stream ended without final translation payload");
  }
  return finalResult;
}

export function reviseSegment(payload: {
  request_id: string;
  segment_index: number;
  editor: string;
  updated_text: string;
  reason?: string;
}): Promise<TranslationResult> {
  return jsonRequest("/api/v1/revise", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export function parseGlossaryContent(content: string): Promise<GlossaryRule[]> {
  return jsonRequest("/api/v1/glossary/parse", {
    method: "POST",
    body: JSON.stringify({ content, format: "auto" }),
  });
}

export function submitBatchJob(payload: {
  segments: string[];
  source_lang: string | null;
  target_lang: string;
  style: string;
  domain: string;
  route_mode: string;
  glossary: GlossaryRule[];
  protected_brands: string[];
}): Promise<BatchJobRecord> {
  return jsonRequest("/api/v1/batch", {
    method: "POST",
    body: JSON.stringify(payload),
  });
}

export function getBatchJob(jobId: string): Promise<BatchJobRecord> {
  return jsonRequest(`/api/v1/batch/${encodeURIComponent(jobId)}`);
}

export function controlBatchJob(
  jobId: string,
  action: "pause" | "resume" | "cancel"
): Promise<BatchJobRecord> {
  return jsonRequest(`/api/v1/batch/${encodeURIComponent(jobId)}/${action}`, {
    method: "POST",
  });
}

export function exportUrl(requestId: string, format: ExportFormat): string {
  return `/api/v1/export/${encodeURIComponent(requestId)}?format=${format}`;
}
