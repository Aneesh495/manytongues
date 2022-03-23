"""Aggregates Rust held-out evaluation reports, multi-seed comparison outputs,
and direct-vs-pivot statistics into formatted Markdown & JSON capability matrices."""

from __future__ import annotations

import json
import pathlib
from typing import Dict, List


def build_capability_matrix_summary(
    evidence_dir: pathlib.Path,
    out_md: pathlib.Path | None = None,
) -> Dict:
    """Combines rust_eval.json, capability_matrix.json, and comparison_report.json
    into unified per-pair and per-trajectory summaries."""
    rust_eval_path = evidence_dir / "rust_eval.json"
    matrix_path = evidence_dir / "capability_matrix.json"
    cmp_path = evidence_dir / "comparison_report.json"

    rust_eval = json.loads(rust_eval_path.read_text(encoding="utf-8")) if rust_eval_path.exists() else {}
    matrix = json.loads(matrix_path.read_text(encoding="utf-8")) if matrix_path.exists() else {}
    cmp_rep = json.loads(cmp_path.read_text(encoding="utf-8")) if cmp_path.exists() else {}

    cells = matrix.get("cells", [])
    status_counts: Dict[str, int] = {}
    evaluated_cells: List[Dict] = []

    for c in cells:
        st = c.get("status", "unknown")
        status_counts[st] = status_counts.get(st, 0) + 1
        if (c.get("eval_sentences") or 0) > 0:
            evaluated_cells.append(
                {
                    "pair": f"{c['source']} -> {c['target']}",
                    "status": st,
                    "hops": " -> ".join(c.get("hops", [])),
                    "eval_sentences": c.get("eval_sentences", 0),
                    "bleu": c.get("bleu"),
                    "chrf": c.get("chrf"),
                    "numeric_preservation": c.get("numeric_preservation"),
                    "ceiling": c.get("confidence_ceiling"),
                }
            )

    evaluated_cells.sort(key=lambda r: (r["status"], -(r["chrf"] or 0.0)))
    seed_models = cmp_rep.get("multilingual_seeds", [])
    bilingual = cmp_rep.get("bilingual_baselines", [])

    summary = {
        "total_matrix_cells": len(cells),
        "status_counts": status_counts,
        "evaluated_pair_count": len(evaluated_cells),
        "rust_overall_bleu4": rust_eval.get("bleu4"),
        "rust_overall_chrf_pp": rust_eval.get("chrf_pp"),
        "rust_overall_numeric_preservation": rust_eval.get("numeric_preservation"),
        "multilingual_seed_scores": [
            {"seed": s.get("seed"), "chrf": s.get("overall_chrf"), "bleu": s.get("overall_bleu")}
            for s in seed_models
        ],
        "bilingual_scores": [
            {"pair": b.get("pair"), "chrf": b.get("chrf"), "bleu": b.get("bleu")}
            for b in bilingual
        ],
        "top_evaluated_cells": evaluated_cells[:25],
    }

    if out_md is not None:
        lines = [
            "# ManyTongues Language-Direction Capability Matrix",
            "",
            f"- Total directed cells tracked: **{summary['total_matrix_cells']}**",
            f"- Status counts: `{json.dumps(status_counts)}`",
            "",
            "## Multi-Seed & Baseline Comparison",
            "",
            "| System | Overall BLEU-4 | Overall chrF++ |",
            "| :--- | ---: | ---: |",
        ]
        for s in seed_models:
            lines.append(
                f"| Multilingual Seed {s.get('seed')} | {s.get('overall_bleu', 0.0):.2f} | {s.get('overall_chrf', 0.0):.2f} |"
            )
        for b in bilingual:
            lines.append(
                f"| Bilingual `{b.get('pair')}` | {b.get('bleu', 0.0):.2f} | {b.get('chrf', 0.0):.2f} |"
            )

        lines.extend(
            [
                "",
                "## Held-Out Pair Breakdown (Top 25 Evaluated)",
                "",
                "| Direction | Status | Hop Path | Sentences | chrF++ | Numeric | Ceiling |",
                "| :--- | :--- | :--- | ---: | ---: | ---: | ---: |",
            ]
        )
        for cell in summary["top_evaluated_cells"]:
            chrf_s = f"{cell['chrf']:.2f}" if cell["chrf"] is not None else "N/A"
            num_s = f"{cell['numeric_preservation']:.2%}" if cell["numeric_preservation"] is not None else "N/A"
            ceil_v = cell.get("ceiling")
            ceil_s = f"{ceil_v:.2f}" if ceil_v is not None else "-"
            lines.append(
                f"| `{cell['pair']}` | `{cell['status']}` | `{cell['hops']}` | {cell['eval_sentences']} | {chrf_s} | {num_s} | {ceil_s} |"
            )

        out_md.parent.mkdir(parents=True, exist_ok=True)
        out_md.write_text("\n".join(lines) + "\n", encoding="utf-8")

    return summary
