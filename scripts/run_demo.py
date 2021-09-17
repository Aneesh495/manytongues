#!/usr/bin/env python3
"""Runs the required ManyTongues code-switched product note demonstration (direct vs pivot with glossary)."""

from __future__ import annotations

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def main() -> int:
    rust_bin = ROOT / "target" / "release" / "manytongues"
    if not rust_bin.exists():
        rust_bin = ROOT / "target" / "debug" / "manytongues"
    cmd = [str(rust_bin), "demo"]
    vocab = ROOT / "models" / "manytongues.mtvoc"
    model = ROOT / "models" / "manytongues_seed17.mtw"
    tm = ROOT / "data" / "processed" / "train.jsonl"
    if vocab.exists():
        cmd += ["--vocab", str(vocab)]
    if model.exists():
        cmd += ["--model", str(model)]
    if tm.exists():
        cmd += ["--tm-corpus", str(tm)]
    out_file = ROOT / "evidence" / "demo_result.json"
    cmd += ["--out", str(out_file)]

    proc = subprocess.run(cmd, check=True, capture_output=True, text=True)
    payload = json.loads(proc.stdout)
    summary = {
        "request_id": payload["request_id"],
        "detected_source": payload["detected_source_lang"],
        "target": payload["target_lang"],
        "direct_status": payload["status"],
        "direct_confidence": payload["confidence"],
        "direct_translation": payload["translation"],
        "placeholders_preserved": f"{payload['metrics']['placeholders_preserved']}/{payload['metrics']['placeholders_expected']}",
        "glossary_satisfied": f"{payload['metrics']['glossary_satisfied']}/{payload['metrics']['glossary_hits']}",
        "pivot_status": payload["pivot_comparison"]["status"] if payload.get("pivot_comparison") else None,
        "pivot_confidence": payload["pivot_comparison"]["confidence"] if payload.get("pivot_comparison") else None,
        "pivot_translation": payload["pivot_comparison"]["translation"] if payload.get("pivot_comparison") else None,
    }
    print(json.dumps(summary, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
