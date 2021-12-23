export interface ClientSubtitleCue {
  index: number;
  timing: string;
  text: string;
}

export function parseClientSrt(raw: string): ClientSubtitleCue[] {
  const blocks = raw.replace(/\r\n/g, "\n").split(/\n\n+/);
  const cues: ClientSubtitleCue[] = [];
  for (const blk of blocks) {
    const lines = blk.split("\n").map((l) => l.trimEnd());
    const arrowIdx = lines.findIndex((l) => l.includes("-->"));
    if (arrowIdx === -1) continue;
    const timing = lines[arrowIdx].trim();
    const text = lines.slice(arrowIdx + 1).join(" ").trim();
    if (text) {
      cues.push({ index: cues.length + 1, timing, text });
    }
  }
  return cues;
}

export function downloadTextBlob(filename: string, content: string, mime = "text/plain;charset=utf-8"): void {
  const blob = new Blob([content], { type: mime });
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a");
  a.href = url;
  a.download = filename;
  a.click();
  URL.revokeObjectURL(url);
}
