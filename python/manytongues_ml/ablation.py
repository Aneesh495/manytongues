"""Controlled ablation runner comparing sampling schedules, back-translation,
and subword tokenization independently of downstream architecture."""

from __future__ import annotations

import json
import pathlib
import subprocess
from typing import Dict, List


def run_vocab_ablation(
    rust_bin: pathlib.Path,
    vocab_path: pathlib.Path,
    dev_corpus: pathlib.Path,
    out_path: pathlib.Path,
) -> Dict:
    """Runs independent Unigram vs BPE tokenization and lexicon evaluation on frozen dev."""
    proc = subprocess.run(
        [
            str(rust_bin),
            "vocab",
            "eval",
            "--vocab",
            str(vocab_path),
            "--corpus",
            str(dev_corpus),
            "--out",
            str(out_path),
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    return json.loads(proc.stdout)


def summarize_seed_variance(seed_reports: List[Dict]) -> Dict:
    """Computes mean and standard deviation across the 3 training seeds."""
    if not seed_reports:
        return {"seeds": 0, "mean_chrf": 0.0, "std_chrf": 0.0}
    vals = [float(r["mean_chrf"]) for r in seed_reports]
    mean = sum(vals) / len(vals)
    var = sum((v - mean) ** 2 for v in vals) / len(vals)
    return {
        "seeds": len(vals),
        "per_seed_chrf": {r["seed"]: r["mean_chrf"] for r in seed_reports},
        "mean_chrf": round(mean, 3),
        "std_chrf": round(var ** 0.5, 3),
    }
