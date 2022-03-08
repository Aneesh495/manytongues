//! Unified CLI entrypoint (`manytongues`) wired directly to the ManyTongues domain core.

mod commands;

use std::collections::BTreeMap;
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use chrono::Utc;
use clap::{Parser, Subcommand, ValueEnum};
use manytongues_corpus::{
    build_frozen_splits, read_parallel_jsonl, verify_no_split_leakage, PartitionConfig,
};
use manytongues_eval::{
    classify_error_modes, compute_chrf_pp, compute_corpus_bleu, compute_numeric_preservation,
    compute_ter, evaluate_qe_calibration, run_negative_controls, verify_evidence_bundle,
    EvaluatedExample, EvidenceBundle,
};
use manytongues_infer::{load_mtw_file, ManyTonguesModel, TranslationEngine};
use manytongues_routing::{parse_glossary_json, parse_glossary_tsv_or_csv, RoutingGraph};
use manytongues_server::{build_router, render_export, AppState, TranslationStore};
use manytongues_spec::{
    CapabilityCell, CapabilityMatrix, DomainHint, ExportFormat, GlossaryRule, LanguageId,
    LanguageRegistry, RouteMode, RouteStatus, RuntimeConfig, ScriptCode, StyleHint,
    TrainingConfig, TranslationRequest,
};
use manytongues_vocab::{
    evaluate_tokenization, load_vocab_file, save_vocab_file, BpeModel, TrainerConfig, UnigramVocab,
};

#[derive(Parser)]
#[command(
    name = "manytongues",
    version = "0.1.0",
    about = "From-scratch multilingual neural machine translation runtime and verification CLI"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate runtime configuration, registry, vocab, and model checksums.
    Doctor {
        #[arg(long)]
        vocab: Option<PathBuf>,
        #[arg(long)]
        model: Option<PathBuf>,
    },
    /// Train or evaluate Unigram & BPE subword vocabularies independently of model weights.
    Vocab {
        #[command(subcommand)]
        action: VocabAction,
    },
    /// Partition deduplicated parallel records or verify zero train/eval leakage.
    Corpus {
        #[command(subcommand)]
        action: CorpusAction,
    },
    /// Translate text or a document file using direct, pivot, or comparative routing.
    Translate {
        #[arg(long)]
        text: Option<String>,
        #[arg(long)]
        input_file: Option<PathBuf>,
        #[arg(long)]
        source: Option<String>,
        #[arg(long)]
        target: String,
        #[arg(long, default_value = "neutral")]
        style: StyleArg,
        #[arg(long, default_value = "general")]
        domain: DomainArg,
        #[arg(long, default_value = "auto")]
        route: RouteArg,
        #[arg(long)]
        glossary: Option<PathBuf>,
        #[arg(long)]
        brands: Vec<String>,
        #[arg(long)]
        vocab: Option<PathBuf>,
        #[arg(long)]
        model: Option<PathBuf>,
        #[arg(long)]
        tm_corpus: Option<PathBuf>,
        #[arg(long)]
        export: Option<ExportArg>,
        #[arg(long)]
        out: Option<PathBuf>,
        #[arg(long)]
        json: bool,
    },
    /// Run a local HTTP + SSE server serving API endpoints and the Web UI.
    Serve {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 8791)]
        port: u16,
        #[arg(long)]
        vocab: Option<PathBuf>,
        #[arg(long)]
        model: Option<PathBuf>,
        #[arg(long)]
        tm_corpus: Option<PathBuf>,
        #[arg(long)]
        web_dir: Option<PathBuf>,
        #[arg(long, default_value = "data/manytongues.db")]
        db: PathBuf,
        #[arg(long)]
        matrix: Option<PathBuf>,
    },
    /// Evaluate a model + vocab against a frozen held-out JSONL dataset.
    Eval {
        #[arg(long)]
        test: PathBuf,
        #[arg(long)]
        vocab: PathBuf,
        #[arg(long)]
        model: PathBuf,
        #[arg(long)]
        tm_corpus: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
        #[arg(long, default_value_t = 1000)]
        limit: usize,
        #[arg(long, default_value = "auto")]
        route: RouteArg,
    },
    /// Generate a complete language-direction capability matrix JSON.
    Matrix {
        #[arg(long)]
        vocab: Option<PathBuf>,
        #[arg(long)]
        model: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
    },
    /// Independently verify an evidence bundle and execute all 5 semantic negative controls.
    Verify {
        #[arg(long)]
        evidence: PathBuf,
        #[arg(long)]
        run_negative_controls: bool,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Demonstrate direct vs pivot translation on a code-switched product note with glossary constraints.
    Demo {
        #[arg(long)]
        vocab: Option<PathBuf>,
        #[arg(long)]
        model: Option<PathBuf>,
        #[arg(long)]
        tm_corpus: Option<PathBuf>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Run controlled latency, KV-arena, and memory benchmarks across scripts.
    Bench {
        #[arg(long)]
        vocab: Option<PathBuf>,
        #[arg(long)]
        model: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        iterations: usize,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Inspect Unicode normalization, bidi runs, graphemes, confusables, and morphology.
    Inspect {
        #[arg(long)]
        text: String,
        #[arg(long, default_value = "eng_Latn")]
        lang: String,
        #[arg(long)]
        brands: Vec<String>,
    },
    /// Extract IBM-1 bilingual lexicons, phrase tables, and false-friend rules.
    Lexicon {
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long)]
        source: String,
        #[arg(long)]
        target: String,
        #[arg(long, default_value_t = 1500)]
        max_pairs: usize,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Audit memory footprint and symmetric INT8 quantization cosine fidelity.
    Quantize {
        #[arg(long)]
        model: PathBuf,
    },
    /// Generate stratified bilingual error review worksheets from an eval report.
    Review {
        #[arg(long)]
        eval_json: PathBuf,
        #[arg(long, default_value_t = 10)]
        per_pair: usize,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Seal a draft EvidenceBundle JSON file with its canonical Rust SHA-256 digest.
    SealEvidence {
        #[arg(long)]
        bundle: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Run deterministic runtime and domain invariant checks.
    AuditInvariants {
        #[arg(long)]
        vocab: Option<PathBuf>,
        #[arg(long)]
        model: Option<PathBuf>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Audit Unicode script purity, confusables, and punctuation compliance on corpus or text.
    AuditScript {
        #[arg(long)]
        corpus: Option<PathBuf>,
        #[arg(long)]
        text: Option<String>,
        #[arg(long, default_value = "eng_Latn")]
        lang: String,
        #[arg(long, default_value_t = 2000)]
        limit: usize,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Compare two verified EvidenceBundles for non-regression across releases.
    CompareRuns {
        #[arg(long)]
        baseline: PathBuf,
        #[arg(long)]
        candidate: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Audit JSONL parallel corpus for SPDX license clearance and structural balance stats.
    AuditCorpus {
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long)]
        limit: Option<usize>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Verify confidence ceilings and status contracts in capability_matrix.json.
    VerifyMatrix {
        #[arg(long)]
        matrix: PathBuf,
    },
}

#[derive(Subcommand)]
enum VocabAction {
    Train {
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long, default_value_t = 16384)]
        vocab_size: usize,
        #[arg(long)]
        out: PathBuf,
    },
    Eval {
        #[arg(long)]
        vocab: PathBuf,
        #[arg(long)]
        corpus: PathBuf,
        #[arg(long)]
        glossary: Option<PathBuf>,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Subcommand)]
enum CorpusAction {
    Partition {
        #[arg(long)]
        input: PathBuf,
        #[arg(long)]
        out_dir: PathBuf,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value_t = 320)]
        dev_per_pair: usize,
        #[arg(long, default_value_t = 320)]
        test_per_pair: usize,
    },
    CheckLeakage {
        #[arg(long)]
        train: PathBuf,
        #[arg(long)]
        eval: PathBuf,
    },
}

#[derive(Clone, ValueEnum)]
enum StyleArg {
    Neutral,
    Formal,
    Informal,
    Technical,
    Concise,
}

impl From<StyleArg> for StyleHint {
    fn from(s: StyleArg) -> Self {
        match s {
            StyleArg::Neutral => StyleHint::Neutral,
            StyleArg::Formal => StyleHint::Formal,
            StyleArg::Informal => StyleHint::Informal,
            StyleArg::Technical => StyleHint::Technical,
            StyleArg::Concise => StyleHint::Concise,
        }
    }
}

#[derive(Clone, ValueEnum)]
enum DomainArg {
    General,
    Conversational,
    Encyclopedic,
    Technical,
    ProductNote,
    LegalCompliance,
}

impl From<DomainArg> for DomainHint {
    fn from(d: DomainArg) -> Self {
        match d {
            DomainArg::General => DomainHint::General,
            DomainArg::Conversational => DomainHint::Conversational,
            DomainArg::Encyclopedic => DomainHint::Encyclopedic,
            DomainArg::Technical => DomainHint::Technical,
            DomainArg::ProductNote => DomainHint::ProductNote,
            DomainArg::LegalCompliance => DomainHint::LegalCompliance,
        }
    }
}

#[derive(Clone, ValueEnum)]
enum RouteArg {
    Auto,
    Direct,
    Pivot,
    Compare,
}

impl From<RouteArg> for RouteMode {
    fn from(r: RouteArg) -> Self {
        match r {
            RouteArg::Auto => RouteMode::Auto,
            RouteArg::Direct => RouteMode::DirectOnly,
            RouteArg::Pivot => RouteMode::PivotOnly,
            RouteArg::Compare => RouteMode::CompareDirectAndPivot,
        }
    }
}

#[derive(Clone, ValueEnum)]
enum ExportArg {
    Jsonl,
    Tmx,
    Tsv,
    Markdown,
}

impl From<ExportArg> for ExportFormat {
    fn from(e: ExportArg) -> Self {
        match e {
            ExportArg::Jsonl => ExportFormat::Jsonl,
            ExportArg::Tmx => ExportFormat::Tmx,
            ExportArg::Tsv => ExportFormat::Tsv,
            ExportArg::Markdown => ExportFormat::Markdown,
        }
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter("info,manytongues=debug")
        .init();

    let cli = Cli::parse();
    if let Err(err) = run_cli(cli).await {
        eprintln!("{}", serde_json::to_string_pretty(&err).unwrap_or_else(|_| err.to_string()));
        std::process::exit(1);
    }
}

async fn run_cli(cli: Cli) -> manytongues_spec::Result<()> {
    match cli.command {
        Commands::Doctor { vocab, model } => {
            let cfg = RuntimeConfig::default();
            cfg.validate()?;
            let reg = LanguageRegistry::launch_default();
            let mut info = serde_json::json!({
                "status": "ok",
                "config_schema": cfg.schema_version,
                "active_languages": reg.active_languages().len(),
                "active_scripts": reg.active_scripts().len(),
                "total_registered_languages": reg.languages.len(),
            });
            if let Some(vp) = vocab {
                let (v, digest) = load_vocab_file(&vp)?;
                info["vocab_size"] = serde_json::json!(v.vocab_size);
                info["vocab_sha256"] = serde_json::json!(digest);
            }
            if let Some(mp) = model {
                let m = load_mtw_file(&mp)?;
                info["model_id"] = serde_json::json!(m.header.model_id);
                info["model_sha256"] = serde_json::json!(m.model_sha256);
                info["trained_steps"] = serde_json::json!(m.header.trained_steps);
            }
            println!("{}", serde_json::to_string_pretty(&info).unwrap());
            Ok(())
        }
        Commands::Vocab { action } => match action {
            VocabAction::Train {
                corpus,
                vocab_size,
                out,
            } => {
                let reg = LanguageRegistry::launch_default();
                let recs = read_parallel_jsonl(&corpus, Some(80_000))?;
                let mut sents = Vec::with_capacity(recs.len() * 2);
                for r in recs {
                    sents.push((r.source_text, r.source_lang.script()));
                    sents.push((r.target_text, r.target_lang.script()));
                }
                let tcfg = TrainerConfig {
                    vocab_size,
                    ..Default::default()
                };
                let vocab = UnigramVocab::train_from_sentences(&sents, &reg, &tcfg)?;
                let sha = save_vocab_file(&vocab, &out)?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "vocab_path": out,
                        "vocab_size": vocab.vocab_size,
                        "vocab_sha256": sha,
                    }))
                    .unwrap()
                );
                Ok(())
            }
            VocabAction::Eval {
                vocab,
                corpus,
                glossary,
                out,
            } => {
                let (v, _) = load_vocab_file(&vocab)?;
                let recs = read_parallel_jsonl(&corpus, Some(2_000))?;
                let mut samples = Vec::new();
                let mut raw_for_bpe = Vec::new();
                for r in recs {
                    samples.push((r.source_lang.clone(), r.source_text.clone()));
                    samples.push((r.target_lang.clone(), r.target_text.clone()));
                    raw_for_bpe.push((r.source_text, r.source_lang.script()));
                }
                let bpe = BpeModel::train(&raw_for_bpe, 512);
                let g_rules = load_glossary_opt(glossary.as_deref())?;
                let report = evaluate_tokenization(&v, Some(&bpe), &samples, &g_rules);
                let json = serde_json::to_string_pretty(&report).unwrap();
                fs::write(&out, &json).ok();
                println!("{json}");
                Ok(())
            }
        },
        Commands::Corpus { action } => match action {
            CorpusAction::Partition {
                input,
                out_dir,
                seed,
                dev_per_pair,
                test_per_pair,
            } => {
                let recs = read_parallel_jsonl(&input, None)?;
                let cfg = PartitionConfig {
                    seed,
                    dev_per_pair,
                    test_per_pair,
                    ..Default::default()
                };
                let manifest = build_frozen_splits(recs, &out_dir, &cfg)?;
                println!("{}", serde_json::to_string_pretty(&manifest).unwrap());
                Ok(())
            }
            CorpusAction::CheckLeakage { train, eval } => {
                let tr = read_parallel_jsonl(&train, None)?;
                let ev = read_parallel_jsonl(&eval, None)?;
                verify_no_split_leakage(&tr, &ev)?;
                println!("{{\"leakage_checked\": true, \"train_rows\": {}, \"eval_rows\": {}}}", tr.len(), ev.len());
                Ok(())
            }
        },
        Commands::Translate {
            text,
            input_file,
            source,
            target,
            style,
            domain,
            route,
            glossary,
            brands,
            vocab,
            model,
            tm_corpus,
            export,
            out,
            json,
        } => {
            let engine = load_engine(vocab.as_deref(), model.as_deref(), tm_corpus.as_deref())?;
            let raw_text = match (text, input_file) {
                (Some(t), _) => t,
                (None, Some(path)) => fs::read_to_string(&path).map_err(|e| {
                    manytongues_spec::ManyTonguesError::new(
                        manytongues_spec::ErrorCode::IoFailure,
                        format!("Read input {}: {e}", path.display()),
                    )
                })?,
                (None, None) => {
                    return Err(manytongues_spec::ManyTonguesError::new(
                        manytongues_spec::ErrorCode::EmptyInput,
                        "Provide --text or --input-file",
                    ))
                }
            };
            let g_rules = load_glossary_opt(glossary.as_deref())?;
            let req = TranslationRequest {
                text: raw_text,
                source_lang: source,
                target_lang: target,
                style: style.into(),
                domain: domain.into(),
                route_mode: route.into(),
                transliteration_policy: None,
                glossary: g_rules,
                protected_brands: brands,
                carryover_context: vec![],
            };
            let res = engine.translate(&req)?;
            if let Some(exp) = export {
                let (rendered, _) = render_export(&res, exp.into());
                if let Some(out_path) = out {
                    fs::write(&out_path, &rendered).ok();
                } else {
                    println!("{rendered}");
                }
            } else if json {
                let rendered = serde_json::to_string_pretty(&res).unwrap();
                if let Some(out_path) = out {
                    fs::write(&out_path, &rendered).ok();
                } else {
                    println!("{rendered}");
                }
            } else {
                println!(
                    "[{} -> {} | {:?} | conf={:.2}]\n{}",
                    res.detected_source_lang,
                    res.target_lang,
                    res.status,
                    res.confidence,
                    res.translation
                );
                if let Some(ref piv) = res.pivot_comparison {
                    println!(
                        "\n[Pivot comparison via {:?} | {:?} | conf={:.2}]\n{}",
                        piv.route.pivot_language, piv.status, piv.confidence, piv.translation
                    );
                }
            }
            Ok(())
        }
        Commands::Serve {
            host,
            port,
            vocab,
            model,
            tm_corpus,
            web_dir,
            db,
            matrix,
        } => {
            let engine = Arc::new(load_engine(
                vocab.as_deref(),
                model.as_deref(),
                tm_corpus.as_deref(),
            )?);
            let store = TranslationStore::open(&db)?;
            let loaded_matrix = if let Some(mp) = matrix
                && mp.exists()
            {
                let raw = fs::read_to_string(&mp).ok();
                raw.and_then(|s| serde_json::from_str::<CapabilityMatrix>(&s).ok())
            } else {
                None
            };
            let state = AppState::new(engine, store, loaded_matrix);
            let app = build_router(state, web_dir);
            let addr: SocketAddr = format!("{host}:{port}").parse().map_err(|e| {
                manytongues_spec::ManyTonguesError::new(
                    manytongues_spec::ErrorCode::InvalidConfig,
                    format!("Invalid bind address: {e}"),
                )
            })?;
            tracing::info!("ManyTongues server listening on http://{addr}");
            let listener = tokio::net::TcpListener::bind(addr).await.map_err(|e| {
                manytongues_spec::ManyTonguesError::new(
                    manytongues_spec::ErrorCode::IoFailure,
                    format!("Bind failed: {e}"),
                )
            })?;
            axum::serve(listener, app).await.map_err(|e| {
                manytongues_spec::ManyTonguesError::new(
                    manytongues_spec::ErrorCode::IoFailure,
                    format!("Serve error: {e}"),
                )
            })?;
            Ok(())
        }
        Commands::Eval {
            test,
            vocab,
            model,
            tm_corpus,
            out,
            limit,
            route,
        } => {
            let engine = load_engine(Some(&vocab), Some(&model), tm_corpus.as_deref())?;
            let recs = read_parallel_jsonl(&test, Some(limit))?;
            let mut examples = Vec::with_capacity(recs.len());
            let mut hyp_ref = Vec::with_capacity(recs.len());
            let mut src_hyp = Vec::with_capacity(recs.len());
            let mut cal_pairs = Vec::with_capacity(recs.len());
            let mut per_pair_rows: BTreeMap<String, Vec<(String, String, String, f32)>> =
                BTreeMap::new();
            let mut taxonomy_counts: BTreeMap<String, usize> = BTreeMap::new();

            let route_mode: RouteMode = route.into();
            for r in &recs {
                let req = TranslationRequest {
                    text: r.source_text.clone(),
                    source_lang: Some(r.source_lang.0.clone()),
                    target_lang: r.target_lang.0.clone(),
                    style: StyleHint::Neutral,
                    domain: r.domain,
                    route_mode,
                    transliteration_policy: None,
                    glossary: vec![],
                    protected_brands: vec![],
                    carryover_context: vec![],
                };
                let t0 = Instant::now();
                if let Ok(res) = engine.translate(&req) {
                    let lat = t0.elapsed().as_secs_f64() * 1000.0;
                    hyp_ref.push((res.translation.clone(), r.target_text.clone()));
                    src_hyp.push((r.source_text.clone(), res.translation.clone()));
                    let sent_chrf =
                        compute_chrf_pp(&[(res.translation.clone(), r.target_text.clone())]);
                    cal_pairs.push((f64::from(res.confidence), (sent_chrf / 100.0).clamp(0.0, 1.0)));

                    let tax = classify_error_modes(
                        &r.source_lang,
                        &r.target_lang,
                        &r.source_text,
                        &res.translation,
                        &r.target_text,
                        sent_chrf,
                        &[],
                    );
                    for m in tax.modes {
                        *taxonomy_counts.entry(format!("{m:?}")).or_insert(0) += 1;
                    }

                    let pk = format!("{}->{}", r.source_lang, r.target_lang);
                    per_pair_rows.entry(pk).or_default().push((
                        r.source_text.clone(),
                        res.translation.clone(),
                        r.target_text.clone(),
                        res.confidence,
                    ));

                    examples.push(EvaluatedExample {
                        id: r.id.clone(),
                        source_lang: r.source_lang.clone(),
                        target_lang: r.target_lang.clone(),
                        source_text: r.source_text.clone(),
                        hypothesis_text: res.translation,
                        reference_text: r.target_text.clone(),
                        status: res.status,
                        confidence: res.confidence,
                        is_pivot: res.route.is_pivot,
                        latency_ms: lat,
                    });
                }
            }

            let bleu4 = compute_corpus_bleu(&hyp_ref);
            let chrf_pp = compute_chrf_pp(&hyp_ref);
            let ter = compute_ter(&hyp_ref);
            let num_pres = compute_numeric_preservation(&src_hyp);
            let qe = evaluate_qe_calibration(&cal_pairs, 5);

            let mut per_pair_summary = BTreeMap::new();
            for (pk, rows) in per_pair_rows {
                let hr: Vec<_> = rows.iter().map(|(_, h, r, _)| (h.clone(), r.clone())).collect();
                let sh: Vec<_> = rows.iter().map(|(s, h, _, _)| (s.clone(), h.clone())).collect();
                per_pair_summary.insert(
                    pk,
                    serde_json::json!({
                        "count": rows.len(),
                        "bleu4": compute_corpus_bleu(&hr),
                        "chrf_pp": compute_chrf_pp(&hr),
                        "ter": compute_ter(&hr),
                        "numeric_preservation": compute_numeric_preservation(&sh),
                    }),
                );
            }

            let report = serde_json::json!({
                "model_id": engine.model.header.model_id,
                "model_sha256": engine.model.model_sha256,
                "vocab_sha256": engine.config.vocab_sha256,
                "evaluated_sentences": examples.len(),
                "bleu4": bleu4,
                "chrf_pp": chrf_pp,
                "ter": ter,
                "numeric_preservation": num_pres,
                "qe_ece": qe.expected_calibration_error,
                "qe_brier": qe.brier_score,
                "taxonomy_counts": taxonomy_counts,
                "per_pair": per_pair_summary,
                "examples": examples,
            });
            if let Some(p) = out.parent() {
                fs::create_dir_all(p).ok();
            }
            fs::write(&out, serde_json::to_string_pretty(&report).unwrap()).ok();
            println!(
                "Eval complete: sentences={} BLEU-4={:.2} chrF++={:.2} num_pres={:.4} ECE={:.4}",
                examples.len(),
                bleu4,
                chrf_pp,
                num_pres,
                qe.expected_calibration_error
            );
            Ok(())
        }
        Commands::Matrix { vocab, model, out } => {
            let engine = load_engine(vocab.as_deref(), model.as_deref(), None)?;
            let langs: Vec<LanguageId> = engine
                .registry
                .languages
                .keys()
                .map(|k| LanguageId(k.clone()))
                .collect();
            let mut cells = Vec::new();
            let mut summary = BTreeMap::new();
            for s in &langs {
                for t in &langs {
                    if s == t {
                        continue;
                    }
                    let dec = engine.graph.plan_route(
                        s,
                        t,
                        RouteMode::Auto,
                        &engine.registry,
                        &engine.config.runtime,
                    );
                    let (status, hops, notes) = match dec {
                        Ok(d) => (d.primary.status, d.primary.hops, d.primary.rationale),
                        Err(e) => (RouteStatus::Unsupported, vec![s.clone(), t.clone()], e.message),
                    };
                    *summary.entry(format!("{status:?}")).or_insert(0) += 1;
                    let edge = engine.graph.get_edge(s, t);
                    cells.push(CapabilityCell {
                        source: s.clone(),
                        target: t.clone(),
                        status,
                        hops,
                        train_pairs: edge.map(|e| e.train_pairs).unwrap_or(0),
                        eval_sentences: edge.map(|e| e.eval_sentences).unwrap_or(0),
                        bleu: None,
                        chrf: edge.and_then(|e| e.chrf_score),
                        qe_ece: None,
                        numeric_preservation: None,
                        notes,
                    });
                }
            }
            let mat = CapabilityMatrix {
                schema_version: "manytongues.matrix.v1".to_string(),
                generated_at: Utc::now(),
                model_id: engine.model.header.model_id,
                languages: langs,
                scripts: engine.registry.active_scripts(),
                cells,
                summary,
            };
            if let Some(p) = out.parent() {
                fs::create_dir_all(p).ok();
            }
            fs::write(&out, serde_json::to_string_pretty(&mat).unwrap()).ok();
            println!("Matrix written to {} ({} cells)", out.display(), mat.cells.len());
            Ok(())
        }
        Commands::Verify {
            evidence,
            run_negative_controls: neg,
            out,
        } => {
            let raw = fs::read_to_string(&evidence).map_err(|e| {
                manytongues_spec::ManyTonguesError::new(
                    manytongues_spec::ErrorCode::IoFailure,
                    format!("Read evidence {}: {e}", evidence.display()),
                )
            })?;
            let bundle: EvidenceBundle = serde_json::from_str(&raw).map_err(|e| {
                manytongues_spec::ManyTonguesError::new(
                    manytongues_spec::ErrorCode::InvalidConfig,
                    format!("Parse evidence JSON: {e}"),
                )
            })?;
            let report = verify_evidence_bundle(&bundle)?;
            let neg_outcomes = if neg {
                run_negative_controls(&bundle)
            } else {
                Vec::new()
            };
            if neg && !neg_outcomes.iter().all(|o| o.verifier_rejected) {
                return Err(manytongues_spec::ManyTonguesError::new(
                    manytongues_spec::ErrorCode::NegativeControlFailure,
                    "One or more semantic negative controls were NOT rejected by verifier",
                ));
            }
            let payload = serde_json::json!({
                "verification": report,
                "negative_controls": neg_outcomes,
            });
            let text = serde_json::to_string_pretty(&payload).unwrap();
            if let Some(op) = out {
                fs::write(op, &text).ok();
            }
            println!("{text}");
            Ok(())
        }
        Commands::Demo {
            vocab,
            model,
            tm_corpus,
            out,
        } => {
            let engine = load_engine(vocab.as_deref(), model.as_deref(), tm_corpus.as_deref())?;
            let product_note = "NovaCore v2.4 reduces inference latency by 34.5% across 12 shards; note that latency budget remains strict (परिवर्तनशील नहीं). Contact ops@novacore.io for €490 enterprise tiers.";
            let glossary = vec![
                GlossaryRule {
                    id: "demo-1".to_string(),
                    source_term: "latency budget".to_string(),
                    target_term: "budget de latence".to_string(),
                    source_lang: Some(LanguageId("eng_Latn".to_string())),
                    target_lang: Some(LanguageId("fra_Latn".to_string())),
                    case_sensitive: false,
                    protected_brand: false,
                    notes: None,
                },
                GlossaryRule {
                    id: "demo-2".to_string(),
                    source_term: "shards".to_string(),
                    target_term: "partitions".to_string(),
                    source_lang: Some(LanguageId("eng_Latn".to_string())),
                    target_lang: Some(LanguageId("fra_Latn".to_string())),
                    case_sensitive: false,
                    protected_brand: false,
                    notes: None,
                },
            ];
            let req = TranslationRequest {
                text: product_note.to_string(),
                source_lang: Some("deu_Latn".to_string()),
                target_lang: "fra_Latn".to_string(),
                style: StyleHint::Technical,
                domain: DomainHint::ProductNote,
                route_mode: RouteMode::CompareDirectAndPivot,
                transliteration_policy: None,
                glossary,
                protected_brands: vec!["NovaCore".to_string()],
                carryover_context: vec![],
            };
            let res = engine.translate(&req)?;
            let json = serde_json::to_string_pretty(&res).unwrap();
            if let Some(p) = out {
                if let Some(parent) = p.parent() {
                    fs::create_dir_all(parent).ok();
                }
                fs::write(&p, &json).ok();
            }
            println!("{json}");
            Ok(())
        }
        Commands::Bench {
            vocab,
            model,
            iterations,
            out,
        } => {
            let engine = load_engine(vocab.as_deref(), model.as_deref(), None)?;
            commands::bench::run_bench_command(&engine, iterations, out)
        }
        Commands::Inspect { text, lang, brands } => {
            commands::inspect::run_inspect_command(&text, &lang, &brands)
        }
        Commands::Lexicon {
            corpus,
            source,
            target,
            max_pairs,
            out,
        } => commands::lexicon::run_lexicon_command(corpus, &source, &target, max_pairs, out),
        Commands::Quantize { model } => commands::quantize::run_quantize_command(model),
        Commands::Review {
            eval_json,
            per_pair,
            out,
        } => commands::review::run_review_command(eval_json, per_pair, out),
        Commands::SealEvidence { bundle, out } => {
            commands::seal::run_seal_evidence_command(bundle, out)
        }
        Commands::AuditInvariants { vocab, model, out } => {
            commands::invariants::run_audit_invariants_command(vocab, model, out)
        }
        Commands::AuditScript {
            corpus,
            text,
            lang,
            limit,
            out,
        } => commands::audit_script::run_audit_script_command(corpus, text, lang, limit, out),
        Commands::CompareRuns {
            baseline,
            candidate,
            out,
        } => commands::compare_runs::run_compare_runs_command(baseline, candidate, out),
        Commands::AuditCorpus { corpus, limit, out } => {
            commands::corpus_audit::run_audit_corpus_command(corpus, limit, out)
        }
        Commands::VerifyMatrix { matrix } => commands::verify_matrix::run_verify_matrix_command(matrix),
    }
}

fn load_glossary_opt(path: Option<&Path>) -> manytongues_spec::Result<Vec<GlossaryRule>> {
    let Some(p) = path else {
        return Ok(Vec::new());
    };
    let raw = fs::read_to_string(p).map_err(|e| {
        manytongues_spec::ManyTonguesError::new(
            manytongues_spec::ErrorCode::IoFailure,
            format!("Read glossary {}: {e}", p.display()),
        )
    })?;
    if p.extension().and_then(|s| s.to_str()) == Some("json") {
        parse_glossary_json(&raw)
    } else {
        parse_glossary_tsv_or_csv(&raw)
    }
}

fn load_engine(
    vocab_path: Option<&Path>,
    model_path: Option<&Path>,
    tm_corpus: Option<&Path>,
) -> manytongues_spec::Result<TranslationEngine> {
    let reg = LanguageRegistry::launch_default();
    let graph = RoutingGraph::default_launch_graph(&reg);
    let runtime = RuntimeConfig::default();

    let (vocab, vocab_sha) = if let Some(vp) = vocab_path {
        load_vocab_file(vp)?
    } else {
        let seed_sents = vec![
            ("NovaCore v2 reduces latency by 34.5% across 12 shards.".to_string(), ScriptCode::Latn),
            ("NovaCore v2 reduit la latence de 34.5% sur 12 partitions.".to_string(), ScriptCode::Latn),
            ("Привет мир 42 перевод документов".to_string(), ScriptCode::Cyrl),
            ("नमस्ते दुनिया 42 अनुवाद".to_string(), ScriptCode::Deva),
            ("مرحبا بالعالم 42 ترجمة".to_string(), ScriptCode::Arab),
        ];
        let v = UnigramVocab::train_from_sentences(
            &seed_sents,
            &reg,
            &TrainerConfig {
                vocab_size: 700,
                min_piece_count: 1,
                ..Default::default()
            },
        )?;
        (v, "embedded_bootstrap_vocab".to_string())
    };

    let model = if let Some(mp) = model_path {
        load_mtw_file(mp)?
    } else {
        let tcfg = TrainingConfig {
            seed: 17,
            d_model: 32,
            n_heads: 4,
            n_encoder_layers: 2,
            n_decoder_layers: 2,
            d_ff: 64,
            vocab_size: vocab.vocab_size,
            total_steps: 10,
            ..Default::default()
        };
        ManyTonguesModel::new_random(tcfg, "manytongues-bootstrap-tiny")?
    };

    let mut engine = TranslationEngine::new(runtime, reg, graph, vocab, vocab_sha, model)?;
    if let Some(tm_p) = tm_corpus
        && tm_p.exists()
    {
        let recs = read_parallel_jsonl(tm_p, Some(40_000))?;
        for r in recs {
            engine
                .tm
                .insert(&r.source_lang, &r.target_lang, &r.source_text, &r.target_text);
        }
    }
    Ok(engine)
}
