//! CLI subcommand for IBM-1 bilingual lexicon extraction, phrase-table induction,
//! and false-friend trap inspection.

use std::fs;
use std::path::PathBuf;

use manytongues_corpus::read_parallel_jsonl;
use manytongues_routing::rules_for_pair;
use manytongues_spec::{LanguageId, Result};
use manytongues_vocab::{extract_phrase_table, extract_symmetrized_lexicon};

pub fn run_lexicon_command(
    corpus: PathBuf,
    source_lang: &str,
    target_lang: &str,
    max_pairs: usize,
    out: Option<PathBuf>,
) -> Result<()> {
    let src_id = LanguageId::parse(source_lang)?;
    let tgt_id = LanguageId::parse(target_lang)?;
    let recs = read_parallel_jsonl(&corpus, Some(50_000))?;

    let mut tokenized = Vec::new();
    for r in recs {
        if r.source_lang == src_id && r.target_lang == tgt_id {
            let s_toks: Vec<String> = r
                .source_text
                .split_whitespace()
                .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
                .filter(|w| !w.is_empty())
                .collect();
            let t_toks: Vec<String> = r
                .target_text
                .split_whitespace()
                .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase())
                .filter(|w| !w.is_empty())
                .collect();
            if !s_toks.is_empty() && !t_toks.is_empty() {
                tokenized.push((s_toks, t_toks));
                if tokenized.len() >= max_pairs {
                    break;
                }
            }
        }
    }

    let lex = extract_symmetrized_lexicon(&tokenized, 5, 0.25);
    let phrases = extract_phrase_table(&tokenized, 3, 4, 2);
    let false_friends = rules_for_pair(&src_id, &tgt_id);

    let payload = serde_json::json!({
        "pair": format!("{src_id}->{tgt_id}"),
        "sentence_pairs_analyzed": tokenized.len(),
        "lexicon_entries": lex.into_iter().take(60).collect::<Vec<_>>(),
        "phrase_entries": phrases.into_iter().take(60).collect::<Vec<_>>(),
        "false_friend_rules": false_friends,
    });
    let text = serde_json::to_string_pretty(&payload).unwrap();
    if let Some(p) = out {
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).ok();
        }
        fs::write(p, &text).ok();
    }
    println!("{text}");
    Ok(())
}
