const RTL_SCRIPTS = new Set(["Arab", "Hebr"]);

export function getScriptDirection(script: string): "rtl" | "ltr" {
  return RTL_SCRIPTS.has(script) ? "rtl" : "ltr";
}

export function extractLanguageScript(langId: string): string {
  const parts = langId.split("_");
  return parts.length >= 2 ? parts[1] : "Latn";
}

export function formatDirectionLabel(langId: string): string {
  const sc = extractLanguageScript(langId);
  return `${langId} (${getScriptDirection(sc).toUpperCase()})`;
}
