use manytongues_routing::{
    apply_glossary_constraints, detect_language, parse_glossary_tsv_or_csv,
    prepare_glossary_substitutions, CarryoverWindow, RoutingGraph,
};
use manytongues_spec::{
    ErrorCode, LanguageId, LanguageRegistry, RouteMode, RouteStatus, RuntimeConfig,
};

#[test]
fn detector_identifies_multi_script_languages_and_reduces_confidence_on_short_input() {
    let reg = LanguageRegistry::launch_default();
    let es = detect_language("La nueva arquitectura de red mejora la latencia en todos los servidores.", &reg);
    assert_eq!(es.detected_language.as_str(), "spa_Latn");
    assert!(es.confidence > 0.5);

    let hi = detect_language("यह प्रणाली सभी भाषाओं का अनुवाद करती है और संख्या को सुरक्षित रखती है।", &reg);
    assert_eq!(hi.detected_language.as_str(), "hin_Deva");

    let ru = detect_language("Эта система переводит документы и сохраняет числа.", &reg);
    assert_eq!(ru.detected_language.as_str(), "rus_Cyrl");

    let short = detect_language("ok", &reg);
    assert!(short.confidence < 0.45);
}

#[test]
fn routing_graph_distinguishes_direct_pivot_and_blocks_unsupported_high_confidence() {
    let reg = LanguageRegistry::launch_default();
    let graph = RoutingGraph::default_launch_graph(&reg);
    let mut cfg = RuntimeConfig::default();

    // Direct pair: deu_Latn -> fra_Latn
    let direct = graph
        .plan_route(
            &LanguageId("deu_Latn".to_string()),
            &LanguageId("fra_Latn".to_string()),
            RouteMode::CompareDirectAndPivot,
            &reg,
            &cfg,
        )
        .unwrap();
    assert_eq!(direct.primary.status, RouteStatus::ValidatedDirect);
    assert!(direct.pivot_alternative.is_some());
    assert!(direct.pivot_alternative.unwrap().is_pivot);

    // Pivot pair: mar_Deva -> ukr_Cyrl via eng_Latn
    let pivot = graph
        .plan_route(
            &LanguageId("mar_Deva".to_string()),
            &LanguageId("ukr_Cyrl".to_string()),
            RouteMode::Auto,
            &reg,
            &cfg,
        )
        .unwrap();
    assert!(pivot.primary.is_pivot);
    assert_eq!(pivot.primary.pivot_language.as_ref().unwrap().as_str(), "eng_Latn");
    assert!(pivot.estimated_confidence_cap < 0.91);

    // Unseen script ben_Beng must be rejected as Unsupported
    cfg.allow_unvalidated_preview = false;
    let err = graph
        .plan_route(
            &LanguageId("eng_Latn".to_string()),
            &LanguageId("ben_Beng".to_string()),
            RouteMode::Auto,
            &reg,
            &cfg,
        )
        .expect_err("must reject unseen script when preview disabled");
    assert_eq!(err.code, ErrorCode::UnsupportedLanguagePair);
}

#[test]
fn glossary_jargon_parser_and_constraint_enforcement() {
    let tsv = "source_term\ttarget_term\tsource_lang\ttarget_lang\tprotected_brand\nlatency budget\tpresupuesto de latencia\teng_Latn\tspa_Latn\tfalse\nNovaCore\tNovaCore\t\t\ttrue\n";
    let rules = parse_glossary_tsv_or_csv(tsv).unwrap();
    assert_eq!(rules.len(), 2);

    let plan = prepare_glossary_substitutions(
        "NovaCore enforces a strict latency budget of 12 ms.",
        &LanguageId("eng_Latn".to_string()),
        &LanguageId("spa_Latn".to_string()),
        &rules,
    );
    assert_eq!(plan.active_rules.len(), 2);
    assert!(plan.annotated_source.contains("⟦TERM:0⟧"));

    let (rehydrated, checks) = apply_glossary_constraints(
        "⟦TERM:0⟧ impone un estricto ⟦TERM:1⟧ de 12 ms.",
        &plan,
        true,
    );
    assert!(rehydrated.contains("NovaCore"));
    assert!(rehydrated.contains("presupuesto de latencia"));
    assert!(checks.iter().all(|c| c.observed_in_target));
}

#[test]
fn carryover_window_respects_segment_bounds() {
    let mut win = CarryoverWindow::new(2, 120);
    win.push_segment(0, "First sentence.".to_string(), "Primera oracion.".to_string());
    win.push_segment(1, "Second sentence.".to_string(), "Segunda oracion.".to_string());
    win.push_segment(2, "Third sentence.".to_string(), "Tercera oracion.".to_string());
    assert_eq!(win.entries.len(), 2);
    assert_eq!(win.entries.front().unwrap().segment_index, 1);
}
