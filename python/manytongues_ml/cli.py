"""Command-line entry point for ManyTongues Python ML orchestration."""

from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys

import torch

from manytongues_ml.corpus import ingest_opus_corpora
from manytongues_ml.eval_suite import run_comparison_suite
from manytongues_ml.train import run_training_campaign
from manytongues_ml.verifier import run_acceptance_campaign

ROOT = pathlib.Path(__file__).resolve().parents[2]
DEFAULT_RUST_BIN = ROOT / "target" / "release" / "manytongues"


def _resolve_rust_bin() -> pathlib.Path:
    if DEFAULT_RUST_BIN.exists():
        return DEFAULT_RUST_BIN
    dbg = ROOT / "target" / "debug" / "manytongues"
    if dbg.exists():
        return dbg
    return DEFAULT_RUST_BIN


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog="manytongues-ml")
    sub = parser.add_subparsers(dest="cmd", required=True)

    sub.add_parser("doctor")

    p_ing = sub.add_parser("ingest-opus")
    p_ing.add_argument("--profile", default="release", choices=["demo", "release"])
    p_ing.add_argument("--out-dir", type=pathlib.Path, default=ROOT / "data" / "processed")

    p_tr = sub.add_parser("train")
    p_tr.add_argument("--profile", default="release", choices=["demo", "release"])
    p_tr.add_argument("--vocab", type=pathlib.Path, required=True)
    p_tr.add_argument("--data-dir", type=pathlib.Path, required=True)
    p_tr.add_argument("--out-dir", type=pathlib.Path, required=True)

    p_cmp = sub.add_parser("compare")
    p_cmp.add_argument("--data-dir", type=pathlib.Path, required=True)
    p_cmp.add_argument("--models-dir", type=pathlib.Path, required=True)
    p_cmp.add_argument("--vocab", type=pathlib.Path, default=ROOT / "models" / "manytongues.mtvoc")
    p_cmp.add_argument("--out", type=pathlib.Path, required=True)

    p_acc = sub.add_parser("acceptance")
    p_acc.add_argument("--run-id", required=True)
    p_acc.add_argument("--profile", default="release", choices=["demo", "release"])

    args = parser.parse_args(argv)
    rust_bin = _resolve_rust_bin()

    if args.cmd == "doctor":
        print(
            json.dumps(
                {
                    "torch": torch.__version__,
                    "mps_available": torch.backends.mps.is_available(),
                    "rust_bin": str(rust_bin),
                    "rust_bin_exists": rust_bin.exists(),
                },
                indent=2,
            )
        )
        return 0

    if args.cmd == "ingest-opus":
        manifest = ingest_opus_corpora(args.out_dir, rust_bin, profile=args.profile)
        print(json.dumps({"status": "ok", "train": manifest["train"]["total_rows"]}, indent=2))
        return 0

    if args.cmd == "train":
        summary = run_training_campaign(args.vocab, args.data_dir, args.out_dir, profile=args.profile)
        print(json.dumps(summary, indent=2))
        return 0

    if args.cmd == "compare":
        report = run_comparison_suite(args.data_dir, args.models_dir, args.vocab, args.out)
        print(json.dumps({"status": "ok", "out": str(args.out), "tm_chrf": report["retrieval_tm_baseline"]["mean_chrf"]}, indent=2))
        return 0

    if args.cmd == "acceptance":
        res = run_acceptance_campaign(args.run_id, args.profile, rust_bin)
        print(json.dumps({"run_id": res["run_id"], "verified": res["verification_report"]["verification"]["verified"]}, indent=2))
        return 0

    return 1


if __name__ == "__main__":
    sys.exit(main())
