"""Automated Markdown evaluation report generator rendering verified run metrics."""

from __future__ import annotations

import json
import pathlib
from typing import Dict


def generate_evaluation_markdown(ev_dir: pathlib.Path, out_path: pathlib.Path) -> pathlib.Path:
    """Compiles training summary, comparison report, Rust eval, and verification into Markdown."""
    ver = json.loads((ev_dir / "verification_report.json").read_text(encoding="utf-8"))
    cmp_rep = json.loads((ev_dir / "comparison_report.json").read_text(encoding="utf-8"))
    rust_ev = json.loads((ev_dir / "rust_eval.json").read_text(encoding="utf-8"))
    matrix = json.loads((ev_dir / "capability_matrix.json").read_text(encoding="utf-8"))

    lines = [
        "# ManyTongues Evaluation Report",
        "",
        f"- Verified: `{ver['verification']['verified']}`",
        f"- Bundle SHA-256 Valid: `{ver['verification']['bundle_sha256_valid']}`",
        f"- Recomputed BLEU-4: `{ver['verification']['recomputed_bleu4']:.2f}`",
        f"- Recomputed chrF++: `{ver['verification']['recomputed_chrf_pp']:.2f}`",
        f"- Recomputed Numeric Preservation: `{ver['verification']['recomputed_numeric_preservation']:.4f}`",
        f"- Expected Calibration Error (ECE): `{ver['verification']['recomputed_ece']:.4f}`",
        "",
        "## Multilingual Seeds vs Baselines (chrF)",
        "",
        "| System | Mean chrF | Mean Latency (ms) |",
        "| --- | --- | --- |",
    ]

    for s in cmp_rep.get("multilingual_seeds", []):
        lines.append(f"| {s['model_id']} (seed {s['seed']}) | {s['mean_chrf']:.2f} | {s['mean_latency_ms']:.2f} |")
    for b in cmp_rep.get("bilingual_baselines", []):
        lines.append(f"| Baseline: {b['model_id']} | {b['mean_chrf']:.2f} | {b['mean_latency_ms']:.2f} |")
    tm = cmp_rep.get("retrieval_tm_baseline", {})
    lines.append(f"| Retrieval TM Baseline | {tm.get('mean_chrf', 0.0):.2f} | - |")

    lines.extend([
        "",
        "## Direct vs Pivot Routing Comparison (Non-English Pairs)",
        "",
        f"- Direct Non-English Mean chrF: `{cmp_rep['direct_non_en']['mean_chrf']:.2f}`",
        f"- Pivot via `eng_Latn` Mean chrF: `{cmp_rep['pivot_non_en']['mean_chrf']:.2f}`",
        "",
        "## Capability Matrix Summary",
        "",
    ])
    for k, v in sorted(matrix.get("summary", {}).items()):
        lines.append(f"- `{k}`: {v} directed pairs")

    lines.extend([
        "",
        "## Semantic Negative Controls",
        "",
        "| Control ID | Description | Rejected by Verifier |",
        "| --- | --- | --- |",
    ])
    for nc in ver.get("negative_controls", []):
        lines.append(f"| `{nc['control_id']}` | {nc['description']} | `{nc['verifier_rejected']}` |")

    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return out_path
