"""Automated Data Card and Model Card generator derived directly from verified run manifests."""

from __future__ import annotations

import json
import pathlib


def generate_cards(
    split_manifest_path: pathlib.Path,
    train_summary_path: pathlib.Path,
    docs_dir: pathlib.Path,
) -> None:
    splits = json.loads(split_manifest_path.read_text(encoding="utf-8"))
    summary = json.loads(train_summary_path.read_text(encoding="utf-8"))

    # Data Card
    dc_lines = [
        "# ManyTongues Data Card",
        "",
        f"- Split Schema: `{splits['schema_version']}`",
        f"- Leakage Checked: `{splits['leakage_checked']}`",
        f"- Train Rows: `{splits['train']['total_rows']}` (`sha256: {splits['train']['sha256'][:16]}...`)",
        f"- Dev Rows: `{splits['dev']['total_rows']}` (`sha256: {splits['dev']['sha256'][:16]}...`)",
        f"- Test Rows: `{splits['test']['total_rows']}` (`sha256: {splits['test']['sha256'][:16]}...`)",
        f"- Reserved Unseen Test Rows: `{splits['unseen_test']['total_rows']}` (`sha256: {splits['unseen_test']['sha256'][:16]}...`)",
        "",
        "## Training Domain Distribution",
        "",
    ]
    for dom, cnt in sorted(splits["train"]["per_domain"].items()):
        dc_lines.append(f"- `{dom}`: {cnt}")
    (docs_dir / "DATA_CARDS.md").write_text("\n".join(dc_lines) + "\n", encoding="utf-8")

    # Model Card
    mc_lines = [
        "# ManyTongues Model Card",
        "",
        "- Architecture: Pre-RMSNorm Multilingual Encoder-Decoder Transformer with tied embeddings",
        f"- Vocabulary SHA-256: `{summary['vocab_sha256']}`",
        f"- Split Manifest SHA-256: `{summary['split_manifest_sha256']}`",
        "",
        "## Trained Multilingual Seeds",
        "",
        "| Model ID | Seed | Params | Steps | Back-Trans Added | Final Train Loss | Dev Loss | Wall (s) |",
        "| --- | --- | --- | --- | --- | --- | --- | --- |",
    ]
    for run in summary.get("multilingual_seeds", []):
        mc_lines.append(
            f"| `{run['model_id']}` | {run['seed']} | {run['param_count']:,} | {run['steps']} | {run['back_translated_added']} | {run['final_train_loss']:.4f} | {run['dev_loss']:.4f} | {run['wall_seconds']} |"
        )
    (docs_dir / "MODEL_CARD.md").write_text("\n".join(mc_lines) + "\n", encoding="utf-8")
