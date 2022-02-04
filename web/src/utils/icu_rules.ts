export interface LocaleFormatSpec {
  langId: string;
  decimalSeparator: string;
  thousandsSeparator: string;
  openQuote: string;
  closeQuote: string;
  nativeDigits: string | null;
  spaceBeforeDoublePunct: boolean;
}

const LOCALE_SPECS: Record<string, LocaleFormatSpec> = {
  eng_Latn: {
    langId: "eng_Latn",
    decimalSeparator: ".",
    thousandsSeparator: ",",
    openQuote: "“",
    closeQuote: "”",
    nativeDigits: null,
    spaceBeforeDoublePunct: false,
  },
  fra_Latn: {
    langId: "fra_Latn",
    decimalSeparator: ",",
    thousandsSeparator: "\u202F",
    openQuote: "«\u00A0",
    closeQuote: "\u00A0»",
    nativeDigits: null,
    spaceBeforeDoublePunct: true,
  },
  spa_Latn: {
    langId: "spa_Latn",
    decimalSeparator: ",",
    thousandsSeparator: ".",
    openQuote: "«",
    closeQuote: "»",
    nativeDigits: null,
    spaceBeforeDoublePunct: false,
  },
  deu_Latn: {
    langId: "deu_Latn",
    decimalSeparator: ",",
    thousandsSeparator: ".",
    openQuote: "„",
    closeQuote: "“",
    nativeDigits: null,
    spaceBeforeDoublePunct: false,
  },
  arb_Arab: {
    langId: "arb_Arab",
    decimalSeparator: "٫",
    thousandsSeparator: "٬",
    openQuote: "«",
    closeQuote: "»",
    nativeDigits: "٠١٢٣٤٥٦٧٨٩",
    spaceBeforeDoublePunct: false,
  },
  hin_Deva: {
    langId: "hin_Deva",
    decimalSeparator: ".",
    thousandsSeparator: ",",
    openQuote: "“",
    closeQuote: "”",
    nativeDigits: "०१२३४५६७८९",
    spaceBeforeDoublePunct: false,
  },
};

export function getLocaleFormatSpec(langId: string): LocaleFormatSpec {
  return LOCALE_SPECS[langId] ?? LOCALE_SPECS.eng_Latn;
}

export function previewLocalizedDigits(text: string, langId: string): string {
  const spec = getLocaleFormatSpec(langId);
  if (!spec.nativeDigits) {
    return text;
  }
  const digits = Array.from(spec.nativeDigits);
  return text.replace(/[0-9]/g, (d) => digits[Number(d)] ?? d);
}
