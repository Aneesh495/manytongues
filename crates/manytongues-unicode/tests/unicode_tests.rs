use manytongues_spec::{LanguageId, ScriptCode, ScriptDirection, SpanKind, TransliterationPolicy};
use manytongues_unicode::{
    analyze_bidi_runs, analyze_word_morphology, apply_transliteration_policy, convert_numerals,
    detect_confusables, extract_placeholders, format_quantity_for_locale, normalize_for_script,
    normalize_text, profile_scripts, rehydrate_placeholders, segment_code_switch, split_sentences,
    transliterate_to_latin, wrap_bidi_isolates, NormalizationForm, NumeralPolicy,
};

#[test]
fn unicode_nfc_nfd_nfkc_round_trip_and_hangul() {
    let decomposed = "Cafe\u{0301} \u{1112}\u{1161}\u{11AB}";
    let nfc = normalize_text(decomposed, NormalizationForm::Nfc);
    assert_eq!(nfc, "Café 한");

    let compat = "\u{FF21}\u{FF22}\u{FB01} \u{00A0}test";
    let nfkc = normalize_text(compat, NormalizationForm::Nfkc);
    assert_eq!(nfkc, "ABfi  test");
}

#[test]
fn code_switch_segmentation_and_reversible_placeholders() {
    let text = "Upgrade NovaCore v2 by 15.5% for €49.99 via https://docs.novacore.io and नमस्ते दुनिया!";
    let brands = vec!["NovaCore".to_string()];
    let spans = segment_code_switch(text, ScriptCode::Latn, &brands);
    assert!(spans.iter().any(|s| s.kind == SpanKind::ProtectedBrand && s.text == "NovaCore"));
    assert!(spans.iter().any(|s| s.kind == SpanKind::CodeSwitchForeign && s.script == ScriptCode::Deva));
    assert!(spans.iter().any(|s| s.kind == SpanKind::UrlOrEmail));

    let mut extracted = extract_placeholders(text, ScriptCode::Latn, &brands);
    assert!(extracted.masked_text.contains("⟦BRAND:0⟧"));
    assert!(extracted.masked_text.contains("⟦UNIT:"));
    assert!(extracted.masked_text.contains("⟦URL:"));

    let simulated_translation = extracted.masked_text.replace("Upgrade", "Actualiza");
    let (restored, report) = rehydrate_placeholders(&simulated_translation, &mut extracted.map);
    assert!(report.all_preserved);
    assert!(restored.contains("NovaCore"));
    assert!(restored.contains("15.5%"));
    assert!(restored.contains("€49.99"));
}

#[test]
fn detects_dropped_placeholder_integrity_failure() {
    let text = "Transfer 250.50 USD to account 9981.";
    let mut extracted = extract_placeholders(text, ScriptCode::Latn, &[]);
    let (_restored, report) = rehydrate_placeholders("Transfiere a la cuenta.", &mut extracted.map);
    assert!(!report.all_preserved);
    assert_eq!(report.missing_tokens.len(), 2);
}

#[test]
fn transliteration_handles_cyrillic_greek_arabic_and_devanagari() {
    assert_eq!(transliterate_to_latin("Привет мир", ScriptCode::Cyrl), "Privet mir");
    assert_eq!(transliterate_to_latin("Αθήνα", ScriptCode::Grek), "Athina");
    let hi = transliterate_to_latin("नमस्ते", ScriptCode::Deva);
    assert!(hi.to_lowercase().contains("namast"));

    let (_native, dual) = apply_transliteration_policy(
        "Москва",
        ScriptCode::Cyrl,
        TransliterationPolicy::DualDisplay,
        true,
    );
    assert_eq!(dual.as_deref(), Some("Moskva"));
}

#[test]
fn script_profiling_and_sentence_splitter_preserve_decimals_and_multi_script() {
    let doc = "Version 3.14 ships today. क्या यह तैयार है? نعم، جاهز!";
    let prof = profile_scripts(doc);
    assert!(prof.has_code_switch);
    assert!(prof.has_rtl);
    let sents = split_sentences(doc);
    assert_eq!(sents.len(), 3);
    let norm = normalize_for_script("  Hello\u{00AD}   world  ", ScriptCode::Latn);
    assert_eq!(norm, "Hello world");
}

#[test]
fn bidi_isolates_confusables_numeral_localization_and_morphology() {
    let mixed = "مرحبا NovaCore 2026!";
    let runs = analyze_bidi_runs(mixed, ScriptDirection::RightToLeft);
    assert!(runs.len() >= 2);
    let isolated = wrap_bidi_isolates(mixed, ScriptDirection::RightToLeft);
    assert!(isolated.contains('\u{2066}') && isolated.contains('\u{2069}'));

    let spoofed = "Deploy NоvaCore now"; // Cyrillic 'о' inside NovaCore
    let findings = detect_confusables(spoofed, &["NovaCore".to_string()]);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].skeleton, "NovaCore");

    let ar_digits = convert_numerals("2026", &LanguageId("arb_Arab".to_string()), NumeralPolicy::LocalizeTargetDigits);
    assert_eq!(ar_digits, "٢٠٢٦");
    let fr_fmt = format_quantity_for_locale("12.5", &LanguageId("fra_Latn".to_string()), NumeralPolicy::PreserveSourceDigits);
    assert_eq!(fr_fmt, "12,5");

    let morph = analyze_word_morphology("Datensicherheit", &LanguageId("deu_Latn".to_string()));
    assert_eq!(morph.sub_parts, vec!["daten", "sicherheit"]);
}

#[test]
fn locale_decimal_formatting_preserves_requested_source_digit_shapes() {
    let french = LanguageId("fra_Latn".to_string());
    let persian = LanguageId("pes_Arab".to_string());
    for (source, comma) in [("١٢.٥", "١٢,٥"), ("۱۲.۵", "۱۲,۵"), ("१२.५", "१२,५")] {
        assert_eq!(format_quantity_for_locale(source, &french, NumeralPolicy::PreserveSourceDigits), comma);
        assert_eq!(format_quantity_for_locale(source, &french, NumeralPolicy::NormalizeAscii), "12,5");
        assert_eq!(format_quantity_for_locale(source, &persian, NumeralPolicy::LocalizeTargetDigits), "۱۲.۵");
        assert_eq!(format_quantity_for_locale(source, &persian, NumeralPolicy::PreserveSourceDigits), source);
    }
}
