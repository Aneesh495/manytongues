use std::collections::BTreeMap;

use chrono::Utc;
use manytongues_eval::{
    calibrate_confidence, classify_error_modes, compute_chrf_pp, compute_corpus_bleu,
    compute_numeric_preservation, compute_sentence_bleu, compute_ter, evaluate_qe_calibration,
    run_negative_controls, verify_evidence_bundle, ErrorMode, EvaluatedExample, EvidenceBundle,
    PlattCalibrator,
};
use manytongues_spec::{CapabilityMatrix, LanguageId, RevisionEntry, RouteStatus, ScriptCode};

#[test]
fn metrics_compute_bleu_chrf_ter_and_numeric_preservation() {
    let pairs = vec![
        (
            "NovaCore ships version 2.5 with 14% lower latency.".to_string(),
            "NovaCore ships version 2.5 with 14% lower latency.".to_string(),
        ),
        (
            "The server processed 80 requests cleanly.".to_string(),
            "The server processed 80 requests quickly.".to_string(),
        ),
    ];
    let bleu = compute_corpus_bleu(&pairs);
    let chrf = compute_chrf_pp(&pairs);
    let ter = compute_ter(&pairs);
    let num_pres = compute_numeric_preservation(&pairs);

    assert!(bleu > 70.0);
    assert!(chrf > 80.0);
    assert!(ter < 0.2);
    assert!((num_pres - 1.0).abs() < 1e-6);
    assert!(compute_sentence_bleu("hello world test", "hello world test") > 95.0);
}

#[test]
fn error_taxonomy_flags_false_friends_and_numbers() {
    let audit = classify_error_modes(
        &LanguageId("eng_Latn".to_string()),
        &LanguageId("spa_Latn".to_string()),
        "I am actually embarrassed about 45 errors in NovaCore.",
        "Estoy actualmente embarazada sobre 90 errores.",
        "De hecho estoy avergonzado por 45 errores en NovaCore.",
        32.0,
        &["NovaCore".to_string()],
    );
    assert!(audit.modes.contains(&ErrorMode::NumberMismatch));
    assert!(audit.modes.contains(&ErrorMode::NamedEntityDrift));
    assert!(audit.modes.contains(&ErrorMode::FalseFriend));
}

#[test]
fn qe_calibration_and_all_five_negative_controls_must_reject() {
    let cal = PlattCalibrator::default();
    let conf = calibrate_confidence(0.85, &cal);
    assert!(conf > 0.5 && conf < 0.99);

    let report = evaluate_qe_calibration(&[(0.8, 0.8), (0.2, 0.2)], 5);
    assert!(report.expected_calibration_error < 0.25);

    let examples = vec![EvaluatedExample {
        id: "ex1".to_string(),
        source_lang: LanguageId("eng_Latn".to_string()),
        target_lang: LanguageId("spa_Latn".to_string()),
        source_text: "Deploy 12 replicas within 40 ms.".to_string(),
        hypothesis_text: "Despliega 12 replicas en 40 ms.".to_string(),
        reference_text: "Despliega 12 replicas en 40 ms.".to_string(),
        status: RouteStatus::ValidatedDirect,
        confidence: 0.85,
        is_pivot: false,
        latency_ms: 4.2,
    }];
    let hr = vec![(
        examples[0].hypothesis_text.clone(),
        examples[0].reference_text.clone(),
    )];
    let now = Utc::now();
    let rev_hash = RevisionEntry::compute_hash(1, 0, "old", "Despliega 12 replicas en 40 ms.", &now);

    let mut bundle = EvidenceBundle {
        schema_version: "manytongues.evidence.v1".to_string(),
        created_at: now,
        source_revision: "test-sha".to_string(),
        vocab_sha256: "v-sha".to_string(),
        model_sha256: "m-sha".to_string(),
        split_manifest_sha256: "s-sha".to_string(),
        leakage_checked: true,
        claimed_bleu4: compute_corpus_bleu(&hr),
        claimed_chrf_pp: compute_chrf_pp(&hr),
        claimed_numeric_preservation: 1.0,
        claimed_sample_count: 1,
        examples,
        matrix: CapabilityMatrix {
            schema_version: "manytongues.matrix.v1".to_string(),
            generated_at: now,
            model_id: "test".to_string(),
            languages: vec![LanguageId("eng_Latn".to_string()), LanguageId("spa_Latn".to_string())],
            scripts: vec![ScriptCode::Latn],
            cells: vec![],
            summary: BTreeMap::new(),
        },
        provenance_revisions: vec![RevisionEntry {
            revision: 1,
            segment_index: 0,
            editor: "tester".to_string(),
            previous_text: "old".to_string(),
            updated_text: "Despliega 12 replicas en 40 ms.".to_string(),
            reason: Some("typo".to_string()),
            timestamp: now,
            entry_sha256: rev_hash,
        }],
        bundle_sha256: String::new(),
    };
    bundle.seal();

    let ok = verify_evidence_bundle(&bundle).unwrap();
    assert!(ok.verified);

    let neg = run_negative_controls(&bundle);
    assert_eq!(neg.len(), 5);
    assert!(neg.iter().all(|n| n.verifier_rejected));
}
