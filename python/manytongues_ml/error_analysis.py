"""Held-out evaluation slice error analysis grouping model quality across
sentence length bands, numeric density, script families, and failure residuals."""

from __future__ import annotations

import json
import pathlib
from dataclasses import asdict, dataclass
from typing import Dict, List, Sequence

from manytongues_ml.eval_suite import simple_chrf


@dataclass
class SliceMetrics:
    slice_name: str
    count: int
    mean_chrf: float
    numeric_exact_rate: float
    mean_len_ratio: float


def _extract_digits(text: str) -> List[str]:
    buf: List[str] = []
    cur = []
    for ch in text:
        if ch.isdigit() or (ch in ".,%" and cur):
            cur.append(ch)
        else:
            if cur:
                buf.append("".join(cur).strip(".,"))
                cur = []
    if cur:
        buf.append("".join(cur).strip(".,"))
    return [x for x in buf if any(c.isdigit() for c in x)]


def _length_bucket(text: str) -> str:
    n_words = len(text.split())
    if n_words <= 6:
        return "short (1-6 words)"
    if n_words <= 14:
        return "medium (7-14 words)"
    if n_words <= 24:
        return "long (15-24 words)"
    return "very_long (25+ words)"


def _script_bucket(lang_id: str) -> str:
    if "_" in lang_id:
        return lang_id.split("_", 1)[1]
    return "Unknown"


def analyze_error_slices(
    examples: Sequence[Dict],
    out_json: pathlib.Path | None = None,
    out_md: pathlib.Path | None = None,
) -> Dict:
    """Computes stratified error buckets and extracts worst residual examples for review."""
    by_length: Dict[str, List[Dict]] = {}
    by_script_pair: Dict[str, List[Dict]] = {}
    by_numeric: Dict[str, List[Dict]] = {"has_numbers": [], "no_numbers": []}
    scored_rows: List[Dict] = []

    for ex in examples:
        src = ex.get("source_text", "")
        hyp = ex.get("hypothesis_text", "")
        ref = ex.get("reference_text", "")
        sl = ex.get("source_lang", "unk_Unknown")
        tl = ex.get("target_lang", "unk_Unknown")

        sent_chrf = simple_chrf(hyp, ref)
        src_nums = _extract_digits(src)
        hyp_nums = set(_extract_digits(hyp))
        num_ok = all(n in hyp_nums for n in src_nums) if src_nums else True
        len_ratio = len(hyp) / max(1, len(src))

        enriched = {
            "id": ex.get("id", ""),
            "pair": f"{sl}->{tl}",
            "source_text": src,
            "hypothesis_text": hyp,
            "reference_text": ref,
            "chrf": round(sent_chrf, 2),
            "numeric_ok": num_ok,
            "len_ratio": round(len_ratio, 3),
        }
        scored_rows.append(enriched)

        by_length.setdefault(_length_bucket(src), []).append(enriched)
        sk = f"{_script_bucket(sl)}->{_script_bucket(tl)}"
        by_script_pair.setdefault(sk, []).append(enriched)
        by_numeric["has_numbers" if src_nums else "no_numbers"].append(enriched)

    def summarize(group_map: Dict[str, List[Dict]]) -> List[Dict]:
        out: List[Dict] = []
        for k in sorted(group_map.keys()):
            rows = group_map[k]
            n = max(1, len(rows))
            sm = SliceMetrics(
                slice_name=k,
                count=len(rows),
                mean_chrf=round(sum(r["chrf"] for r in rows) / n, 2),
                numeric_exact_rate=round(sum(1 for r in rows if r["numeric_ok"]) / n, 4),
                mean_len_ratio=round(sum(r["len_ratio"] for r in rows) / n, 3),
            )
            out.append(asdict(sm))
        return out

    worst_residuals = sorted(scored_rows, key=lambda r: r["chrf"])[:15]
    report = {
        "total_examples": len(examples),
        "by_length": summarize(by_length),
        "by_script_pair": summarize(by_script_pair),
        "by_numeric_presence": summarize(by_numeric),
        "worst_residuals": worst_residuals,
    }

    if out_json is not None:
        out_json.parent.mkdir(parents=True, exist_ok=True)
        out_json.write_text(json.dumps(report, indent=2), encoding="utf-8")

    if out_md is not None:
        lines = [
            "# ManyTongues Held-Out Error Slice Analysis",
            "",
            f"Total held-out segments analyzed: **{len(examples)}**",
            "",
            "## Quality by Sentence Length",
            "",
            "| Length Band | Count | Mean chrF | Numeric Fidelity | Len Ratio |",
            "| :--- | ---: | ---: | ---: | ---: |",
        ]
        for row in report["by_length"]:
            lines.append(
                f"| {row['slice_name']} | {row['count']} | {row['mean_chrf']:.2f} | "
                f"{row['numeric_exact_rate']:.2%} | {row['mean_len_ratio']:.2f} |"
            )
        lines.extend(
            [
                "",
                "## Quality by Script Transfer Path",
                "",
                "| Script Pair | Count | Mean chrF | Numeric Fidelity | Len Ratio |",
                "| :--- | ---: | ---: | ---: | ---: |",
            ]
        )
        for row in report["by_script_pair"]:
            lines.append(
                f"| {row['slice_name']} | {row['count']} | {row['mean_chrf']:.2f} | "
                f"{row['numeric_exact_rate']:.2%} | {row['mean_len_ratio']:.2f} |"
            )
        lines.extend(["", "## Lowest-Scoring Held-Out Samples for Triage", ""])
        for item in worst_residuals[:8]:
            lines.append(
                f"- `{item['pair']}` (chrF {item['chrf']:.1f}): src=`{item['source_text'][:70]}` | hyp=`{item['hypothesis_text'][:70]}`"
            )
        out_md.parent.mkdir(parents=True, exist_ok=True)
        out_md.write_text("\n".join(lines) + "\n", encoding="utf-8")

    return report
