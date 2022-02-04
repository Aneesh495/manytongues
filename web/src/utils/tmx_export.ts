import type { TranslationResult } from "../types";

function escapeXmlAttrOrText(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&apos;");
}

/**
 * Generates an OASIS XLIFF 1.2 document offline directly in the browser from any
 * `TranslationResult`, preserving segment alignment, confidence, and route provenance.
 */
export function buildXliff12Document(result: TranslationResult): string {
  const srcLang = escapeXmlAttrOrText(result.detected_source_lang);
  const tgtLang = escapeXmlAttrOrText(result.target_lang);
  const units = result.segments
    .map((seg) => {
      const s = escapeXmlAttrOrText(seg.source_text);
      const t = escapeXmlAttrOrText(seg.target_text);
      const stateAttr = result.status.startsWith("validated") ? "translated" : "needs-review-translation";
      return `      <trans-unit id="${seg.index + 1}" extradata="conf=${seg.confidence.toFixed(3)}">
        <source>${s}</source>
        <target state="${stateAttr}">${t}</target>
      </trans-unit>`;
    })
    .join("\n");

  return `<?xml version="1.0" encoding="UTF-8"?>
<xliff version="1.2" xmlns="urn:oasis:names:tc:xliff:document:1.2">
  <file original="manytongues-${escapeXmlAttrOrText(result.request_id)}" source-language="${srcLang}" target-language="${tgtLang}" datatype="plaintext">
    <header>
      <note>Model=${escapeXmlAttrOrText(result.provenance.model_id)} Status=${escapeXmlAttrOrText(result.status)} Route=${escapeXmlAttrOrText(result.route.hops.join("->"))}</note>
    </header>
    <body>
${units}
    </body>
  </file>
</xliff>
`;
}

/**
 * Generates a TMX 1.4b translation memory exchange XML document client-side.
 */
export function buildClientTmxDocument(result: TranslationResult): string {
  const srcLang = escapeXmlAttrOrText(result.detected_source_lang);
  const tgtLang = escapeXmlAttrOrText(result.target_lang);
  const tus = result.segments
    .map((seg) => {
      return `    <tu tuid="${escapeXmlAttrOrText(result.request_id)}-${seg.index}">
      <prop type="mt-status">${escapeXmlAttrOrText(result.status)}</prop>
      <prop type="mt-confidence">${seg.confidence.toFixed(3)}</prop>
      <tuv xml:lang="${srcLang}"><seg>${escapeXmlAttrOrText(seg.source_text)}</seg></tuv>
      <tuv xml:lang="${tgtLang}"><seg>${escapeXmlAttrOrText(seg.target_text)}</seg></tuv>
    </tu>`;
    })
    .join("\n");

  return `<?xml version="1.0" encoding="UTF-8"?>
<tmx version="1.4">
  <header creationtool="ManyTongues" creationtoolversion="0.1.0" datatype="PlainText" segtype="sentence" adminlang="en" srclang="${srcLang}"/>
  <body>
${tus}
  </body>
</tmx>
`;
}
