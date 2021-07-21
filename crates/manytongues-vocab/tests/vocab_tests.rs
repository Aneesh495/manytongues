use manytongues_spec::{
    DomainHint, ErrorCode, GlossaryRule, LanguageId, LanguageRegistry, ScriptCode, StyleHint,
};
use manytongues_vocab::{
    evaluate_tokenization, load_vocab_file, save_vocab_file, BpeModel, TrainerConfig, UnigramVocab,
};
use tempfile::tempdir;

#[test]
fn unigram_train_encode_decode_byte_fallback_and_controls() {
    let reg = LanguageRegistry::launch_default();
    let corpus = vec![
        ("hello world machine translation".to_string(), ScriptCode::Latn),
        ("hola mundo traduccion automatica".to_string(), ScriptCode::Latn),
        ("привет мир машинный перевод".to_string(), ScriptCode::Cyrl),
        ("नमस्ते दुनिया अनुवाद".to_string(), ScriptCode::Deva),
        ("مرحبا بالعالم ترجمة".to_string(), ScriptCode::Arab),
    ];
    let cfg = TrainerConfig {
        vocab_size: 700,
        seed_multiplier: 3,
        max_piece_chars: 10,
        em_iterations: 3,
        shrink_factor: 0.8,
        min_piece_count: 1,
    };
    let vocab = UnigramVocab::train_from_sentences(&corpus, &reg, &cfg).unwrap();
    assert!(vocab.vocab_size <= 700);

    // Unseen Bengali script must round-trip losslessly via byte fallback with zero <unk>
    let unseen = "বাংলা অনুবাদ পরীক্ষামূলক";
    let ids = vocab.encode(unseen, ScriptCode::Beng);
    assert!(!ids.contains(&vocab.special_ids.unk_id));
    assert_eq!(vocab.decode(&ids), unseen);

    // Conditioned sequence injects lang, script, style, domain, and code-switch markers
    let cond = vocab.encode_conditioned(
        "Update ⟦BRAND:0⟧ by 20% नमस्ते",
        &LanguageId("eng_Latn".to_string()),
        &LanguageId("spa_Latn".to_string()),
        StyleHint::Technical,
        DomainHint::ProductNote,
        &[],
    );
    assert!(cond.contains(&vocab.special_ids.cs_start_id));
    assert!(cond.contains(&vocab.special_ids.cs_end_id));
    assert_eq!(cond.last().copied(), Some(vocab.special_ids.eos_id));
}

#[test]
fn vocab_serialization_detects_tampering() {
    let reg = LanguageRegistry::launch_default();
    let corpus = vec![("testing checksum integrity".to_string(), ScriptCode::Latn)];
    let cfg = TrainerConfig {
        vocab_size: 650,
        ..Default::default()
    };
    let vocab = UnigramVocab::train_from_sentences(&corpus, &reg, &cfg).unwrap();
    let dir = tempdir().unwrap();
    let path = dir.path().join("test.mtvoc");
    let digest = save_vocab_file(&vocab, &path).unwrap();
    let (loaded, loaded_digest) = load_vocab_file(&path).unwrap();
    assert_eq!(digest, loaded_digest);
    assert_eq!(loaded.vocab_size, vocab.vocab_size);

    // Tamper payload checksum
    let content = std::fs::read_to_string(&path).unwrap();
    let tampered = content.replace(&digest, &"0".repeat(64));
    std::fs::write(&path, tampered).unwrap();
    let err = load_vocab_file(&path).expect_err("must reject tampered vocab");
    assert_eq!(err.code, ErrorCode::ArtifactChecksumMismatch);
}

#[test]
fn independent_tokenization_and_bpe_evaluation() {
    let reg = LanguageRegistry::launch_default();
    let corpus = vec![
        ("hello world hello translation".to_string(), ScriptCode::Latn),
        ("hola mundo hola traduccion".to_string(), ScriptCode::Latn),
    ];
    let vocab = UnigramVocab::train_from_sentences(
        &corpus,
        &reg,
        &TrainerConfig {
            vocab_size: 650,
            ..Default::default()
        },
    )
    .unwrap();
    let bpe = BpeModel::train(&corpus, 64);
    let samples = vec![
        (LanguageId("eng_Latn".to_string()), "hello world".to_string()),
        (LanguageId("spa_Latn".to_string()), "hola mundo".to_string()),
    ];
    let glossary = vec![GlossaryRule {
        id: "g1".to_string(),
        source_term: "hello".to_string(),
        target_term: "hola".to_string(),
        source_lang: Some(LanguageId("eng_Latn".to_string())),
        target_lang: Some(LanguageId("spa_Latn".to_string())),
        case_sensitive: false,
        protected_brand: false,
        notes: None,
    }];
    let report = evaluate_tokenization(&vocab, Some(&bpe), &samples, &glossary);
    assert_eq!(report.per_language.len(), 2);
    assert!(report.per_language["eng_Latn"].exact_round_trip_rate > 0.99);
    assert_eq!(report.lexicon_coverage.total_terms, 1);
}
