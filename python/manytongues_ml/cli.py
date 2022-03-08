"""Command-line entry point for ManyTongues Python ML orchestration."""

from __future__ import annotations

import argparse
import json
import pathlib
import subprocess
import sys

import torch

from manytongues_ml.checkpoint_inspector import inspect_mtw_checkpoint
from manytongues_ml.corpus import ingest_opus_corpora
from manytongues_ml.error_analysis import analyze_error_slices
from manytongues_ml.eval_suite import run_comparison_suite
from manytongues_ml.gui_probe import run_gui_and_api_probe
from manytongues_ml.matrix_builder import build_capability_matrix_summary
from manytongues_ml.provenance_audit import verify_release_provenance_chain
from manytongues_ml.train import run_training_campaign
from manytongues_ml.verifier import run_acceptance_campaign
from manytongues_ml.vocab_coverage_py import audit_vocab_on_splits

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

    p_err = sub.add_parser("error-analysis")
    p_err.add_argument("--eval-json", type=pathlib.Path, required=True)
    p_err.add_argument("--out-json", type=pathlib.Path, required=True)
    p_err.add_argument("--out-md", type=pathlib.Path, required=True)

    p_mat = sub.add_parser("build-matrix")
    p_mat.add_argument("--evidence-dir", type=pathlib.Path, required=True)
    p_mat.add_argument("--out-md", type=pathlib.Path, required=True)

    p_gui = sub.add_parser("gui-probe")
    p_gui.add_argument("--url", default="http://127.0.0.1:8791")
    p_gui.add_argument("--out", type=pathlib.Path, required=True)

    p_insp = sub.add_parser("inspect-mtw")
    p_insp.add_argument("--model", type=pathlib.Path, required=True)

    p_vcov = sub.add_parser("vocab-audit")
    p_vcov.add_argument("--vocab", type=pathlib.Path, required=True)
    p_vcov.add_argument("--jsonl", type=pathlib.Path, required=True)

    p_prov = sub.add_parser("verify-provenance")
    p_prov.add_argument("--run-id", default="latest")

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

    if args.cmd == "error-analysis":
        payload = json.loads(args.eval_json.read_text(encoding="utf-8"))
        rep = analyze_error_slices(payload.get("examples", []), out_json=args.out_json, out_md=args.out_md)
        print(json.dumps({"total_examples": rep["total_examples"], "worst": len(rep["worst_residuals"])}, indent=2))
        return 0

    if args.cmd == "build-matrix":
        summary = build_capability_matrix_summary(args.evidence_dir, out_md=args.out_md)
        print(json.dumps({"total_cells": summary["total_matrix_cells"], "evaluated": summary["evaluated_pair_count"]}, indent=2))
        return 0

    if args.cmd == "gui-probe":
        probe = run_gui_and_api_probe(args.url, out_json=args.out)
        print(json.dumps({"passed": probe["passed"], "checks": list(probe["checks"].keys())}, indent=2))
        return 0

    if args.cmd == "inspect-mtw":
        rep = inspect_mtw_checkpoint(args.model)
        print(json.dumps(rep, indent=2))
        return 0

    if args.cmd == "vocab-audit":
        rep = audit_vocab_on_splits(args.vocab, args.jsonl)
        print(json.dumps(rep, indent=2))
        return 0

    if args.cmd == "verify-provenance":
        rep = verify_release_provenance_chain(ROOT, run_id=args.run_id)
        print(json.dumps(rep, indent=2))
        return 0 if rep["provenance_verified"] else 1

    return 1


if __name__ == "__main__":
    sys.exit(main())
