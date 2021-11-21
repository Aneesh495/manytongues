use manytongues_spec::{
    DomainHint, ErrorCode, GlossaryRule, LanguageId, LanguageRegistry, ScriptCode, StyleHint,
};
use manytongues_vocab::{
    analyze_vocab_health, evaluate_tokenization, extract_phrase_table, extract_symmetrized_lexicon,
    load_vocab_file, sample_subword_regularization, save_vocab_file, BpeModel, SubwordTrie,
    TrainerConfig, UnigramVocab,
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

    let trie = SubwordTrie::from_vocab(&vocab);
    assert!(trie.node_count() > 10);
    let health = analyze_vocab_health(&vocab, &samples);
    assert!(health.token_shannon_entropy > 0.0);

    let reg_ids = sample_subword_regularization(&vocab, "hello world", ScriptCode::Latn, 0.5, 42);
    assert_eq!(vocab.decode(&reg_ids), "hello world");

    let align_pairs = vec![
        (vec!["hello".to_string(), "world".to_string()], vec!["hola".to_string(), "mundo".to_string()]),
        (vec!["hello".to_string(), "friend".to_string()], vec!["hola".to_string(), "amigo".to_string()]),
    ];
    let lex = extract_symmetrized_lexicon(&align_pairs, 4, 0.2);
    assert!(lex.iter().any(|e| e.source_word == "hello" && e.target_word == "hola"));
    let phrases = extract_phrase_table(&align_pairs, 2, 4, 1);
    assert!(!phrases.is_empty());
}
