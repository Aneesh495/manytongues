use manytongues_corpus::{
    align_documents, audit_corpus_balance, build_frozen_splits, filter_parallel_pair,
    inspect_pair_hygiene, parse_markdown_blocks, parse_subtitles, parse_tmx_records,
    parse_xliff_records, reconstruct_markdown, render_subtitles, simhash64,
    validate_back_translation, verify_no_split_leakage, AlignmentConfig, BackTranslationConfig,
    BackTranslationVerdict, CleaningVerdict, Deduplicator, LicenseLedger, PairFilterOutcome,
    ParallelRecord, PartitionConfig, ShardedCorpusWriter,
};
use manytongues_spec::{DomainHint, ErrorCode, LanguageId, ScriptCode};
use tempfile::tempdir;

fn make_rec(id: &str, src: &str, tgt: &str, s_lang: &str, t_lang: &str) -> ParallelRecord {
    ParallelRecord {
        id: id.to_string(),
        corpus_id: "manytongues_synthetic_fixture".to_string(),
        license: "MIT".to_string(),
        domain: DomainHint::General,
        source_lang: LanguageId(s_lang.to_string()),
        target_lang: LanguageId(t_lang.to_string()),
        source_text: src.to_string(),
        target_text: tgt.to_string(),
        doc_id: None,
        segment_index: 0,
        is_back_translated: false,
    }
}

#[test]
fn license_ledger_rejects_unregistered_corpus() {
    let ledger = LicenseLedger::default_cleared();
    assert!(ledger.verify_corpus("opus_tatoeba_v2023_04_12").is_ok());
    let err = ledger
        .verify_corpus("unlicensed_scrape_2026")
        .expect_err("must reject unregistered corpus");
    assert_eq!(err.code, ErrorCode::CorpusLicenseRejected);
}

#[test]
fn deduplicator_and_leakage_checker_catch_exact_and_near_dups() {
    let r1 = make_rec("1", "This system translates multiple languages accurately.", "Este sistema traduce varios idiomas con precision.", "eng_Latn", "spa_Latn");
    let r2 = make_rec("2", "This system translates multiple languages accurately!", "Este sistema traduce varios idiomas con exactitud.", "eng_Latn", "spa_Latn");
    let r3 = make_rec("3", "Weather reports forecast heavy snow across mountains.", "Los informes meteorologicos pronostican fuertes nevadas en las montanas.", "eng_Latn", "spa_Latn");

    let mut dedup = Deduplicator::new(4);
    let (kept, stats) = dedup.deduplicate(vec![r1.clone(), r1.clone(), r2, r3.clone()]);
    assert_eq!(kept.len(), 2);
    assert!(stats.exact_pair_dups >= 1);
    assert!((simhash64(&r1.source_text) ^ simhash64(&r3.source_text)).count_ones() > 4);

    let err = verify_no_split_leakage(&[r1.clone()], &[r1]).expect_err("must catch overlap");
    assert_eq!(err.code, ErrorCode::CorpusLeakageDetected);
}

#[test]
fn document_alignment_and_pair_filtering() {
    let aligned = align_documents(
        "First sentence stays short. Second sentence merges cleanly! Third sentence ends.",
        "Primera oracion corta; segunda oracion unida! Tercera oracion termina.",
    );
    assert!(!aligned.is_empty());

    let ok = filter_parallel_pair(
        "Release notes cover ten updates.",
        "Las notas de la version cubren diez actualizaciones.",
        ScriptCode::Latn,
        ScriptCode::Latn,
        &AlignmentConfig::default(),
    );
    assert_eq!(ok, PairFilterOutcome::Accepted);

    let bad = filter_parallel_pair(
        "Release notes cover ten updates.",
        "Привет мир сегодня и завтра тут.",
        ScriptCode::Latn,
        ScriptCode::Latn,
        &AlignmentConfig::default(),
    );
    assert_eq!(bad, PairFilterOutcome::RejectedScriptMismatch);
}

#[test]
fn frozen_splits_separate_unseen_languages_and_prevent_leakage() {
    let topics = [
        ("Alpha telemetry pipelines export latency histograms.", "Los pipelines de telemetria Alpha exportan histogramas de latencia."),
        ("Bridge cables require tension inspection every winter.", "Los cables del puente requieren inspeccion de tension cada invierno."),
        ("Coastal ferries adjust schedules during monsoon tides.", "Los ferris costeros ajustan horarios durante mareas de monzon."),
        ("Desert observatories calibrate infrared mirrors overnight.", "Los observatorios del desierto calibran espejos infrarrojos por la noche."),
        ("Electric locomotives recover braking energy downhill.", "Las locomotoras electricas recuperan energia de frenado cuesta abajo."),
        ("Forestry drones map canopy moisture after rainfall.", "Los drones forestales mapean la humedad del dosel tras la lluvia."),
        ("Glacier sensors record meltwater salinity changes.", "Los sensores glaciares registran cambios de salinidad del deshielo."),
        ("Harbor pilots navigate narrow channels through dense fog.", "Los practicos del puerto navegan canales estrechos entre niebla densa."),
        ("Industrial kilns regulate ceramic firing temperatures.", "Los hornos industriales regulan temperaturas de coccion ceramica."),
        ("Journal editors verify primary archival citations carefully.", "Los editores verifican cuidadosamente las citas de archivo primarias."),
        ("Kitchen scales measure yeast quantities down to tenths.", "Las balanzas de cocina miden cantidades de levadura hasta decimas."),
        ("Lunar rovers store dust samples inside sealed canisters.", "Los rovers lunares guardan muestras de polvo en recipientes sellados."),
        ("Mountain shelters stock solar batteries before autumn.", "Los refugios de montana almacenan baterias solares antes del otono."),
        ("Network routers prioritize deterministic control packets.", "Los enrutadores de red priorizan paquetes de control deterministas."),
        ("Orchard growers prune apple branches during dormancy.", "Los fruticultores podan ramas de manzano durante el reposo."),
        ("Printing presses align four ink plates accurately.", "Las prensas de impresion alinean cuatro planchas de tinta con precision."),
    ];
    let mut rows = Vec::new();
    for (i, (s, t)) in topics.iter().enumerate() {
        rows.push(make_rec(&format!("en-es-{i}"), s, t, "eng_Latn", "spa_Latn"));
    }
    rows.push(make_rec(
        "unseen-bn",
        "Held out script benchmark sentence.",
        "সংরক্ষিত স্ক্রিপ্ট বেঞ্চমার্ক বাক্য।",
        "eng_Latn",
        "ben_Beng",
    ));

    let dir = tempdir().unwrap();
    let cfg = PartitionConfig {
        dev_per_pair: 4,
        test_per_pair: 4,
        ..Default::default()
    };
    let manifest = build_frozen_splits(rows, dir.path(), &cfg).unwrap();
    assert!(manifest.leakage_checked);
    assert_eq!(manifest.dev.total_rows, 3);
    assert_eq!(manifest.test.total_rows, 4);
    assert_eq!(manifest.unseen_test.total_rows, 1);
    assert_eq!(manifest.train.total_rows, 9);
}

#[test]
fn tmx_xliff_markdown_srt_sharding_and_hygiene_work() {
    let tmx = r#"<tmx version="1.4"><body><tu><tuv xml:lang="en"><seg>Hello world</seg></tuv><tuv xml:lang="es"><seg>Hola mundo</seg></tuv></tu></body></tmx>"#;
    let tmx_recs = parse_tmx_records(tmx, "c1", "CC-BY", &LanguageId("eng_Latn".into()), &LanguageId("spa_Latn".into())).unwrap();
    assert_eq!(tmx_recs.len(), 1);

    let xliff = r#"<xliff version="2.0"><file><unit><segment><source>Server ready</source><target>Servidor listo</target></segment></unit></file></xliff>"#;
    let xliff_recs = parse_xliff_records(xliff, "c2", "MIT", &LanguageId("eng_Latn".into()), &LanguageId("spa_Latn".into())).unwrap();
    assert_eq!(xliff_recs.len(), 1);

    let md = "# Title\n\n```rust\nlet x = 1;\n```\n\nBody text.";
    let mut blks = parse_markdown_blocks(md);
    assert_eq!(blks.iter().filter(|b| b.translatable).count(), 2);
    blks[0].content = "Titulo".into();
    assert!(reconstruct_markdown(&blks).contains("```rust"));

    let (is_vtt, mut cues) = parse_subtitles("1\n00:00:01,000 --> 00:00:02,000\nHello\n");
    assert!(!is_vtt);
    cues[0].text_lines = vec!["Hola".into()];
    assert!(render_subtitles(is_vtt, &cues).contains("00:00:01,000 --> 00:00:02,000"));

    assert_eq!(inspect_pair_hygiene("Good text", "Buen texto"), CleaningVerdict::Clean);
    assert_eq!(inspect_pair_hygiene("Broken <div>html", "Bad"), CleaningVerdict::RejectedHtmlLeakage);

    let bt_ok = validate_back_translation(
        "El servidor procesa 42 paquetes.",
        "The server processes 42 packets.",
        Some("The server processes 42 packets."),
        ScriptCode::Latn,
        ScriptCode::Latn,
        &BackTranslationConfig::default(),
    );
    assert_eq!(bt_ok, BackTranslationVerdict::Accepted);

    let dir = tempdir().unwrap();
    let mut sw = ShardedCorpusWriter::new(dir.path(), "part", 1, 8192).unwrap();
    sw.write_record(&tmx_recs[0]).unwrap();
    sw.write_record(&xliff_recs[0]).unwrap();
    let sm = sw.finish().unwrap();
    assert_eq!(sm.shards.len(), 2);
    assert!(audit_corpus_balance(&tmx_recs).distinct_pairs == 1);
}
