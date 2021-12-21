//! Bilingual error review worksheet generator command.

use std::fs;
use std::path::PathBuf;

use manytongues_eval::{generate_review_worksheet, EvaluatedExample};
use manytongues_spec::{ErrorCode, ManyTonguesError, Result};

pub fn run_review_command(
    eval_json: PathBuf,
    per_pair: usize,
    out: Option<PathBuf>,
) -> Result<()> {
    let raw = fs::read_to_string(&eval_json).map_err(|e| {
        ManyTonguesError::new(
            ErrorCode::IoFailure,
            format!("Cannot read eval JSON {}: {e}", eval_json.display()),
        )
    })?;
    let val: serde_json::Value = serde_json::from_str(&raw).map_err(|e| {
        ManyTonguesError::new(ErrorCode::InvalidConfig, format!("Invalid JSON: {e}"))
    })?;
    let examples: Vec<EvaluatedExample> = serde_json::from_value(
        val.get("examples").cloned().unwrap_or_else(|| serde_json::json!([])),
    )
    .map_err(|e| ManyTonguesError::new(ErrorCode::InvalidConfig, format!("Parse examples: {e}")))?;

    let worksheet = generate_review_worksheet(&examples, per_pair);
    let text = serde_json::to_string_pretty(&worksheet).unwrap();
    if let Some(p) = out {
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent).ok();
        }
        fs::write(p, &text).ok();
    }
    println!("{text}");
    Ok(())
}
