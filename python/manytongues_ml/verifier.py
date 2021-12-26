"""Acceptance campaign (G01-G06) and independent verifier orchestration."""

from __future__ import annotations

import datetime
import hashlib
import json
import pathlib
import subprocess
from typing import Dict, List

from manytongues_ml.corpus import ingest_opus_corpora
from manytongues_ml.eval_suite import evaluate_model_batched, run_comparison_suite
from manytongues_ml.train import load_jsonl_records, run_training_campaign

ROOT = pathlib.Path(__file__).resolve().parents[2]


def run_acceptance_campaign(
    run_id: str,
    profile: str,
    rust_bin: pathlib.Path,
) -> Dict:
    """Runs the complete end-to-end campaign and emits a verified EvidenceBundle."""
    data_dir = ROOT / "data" / "processed"
    models_dir = ROOT / "models"
    ev_dir = ROOT / "evidence" / "runs" / run_id
    ev_dir.mkdir(parents=True, exist_ok=True)

    # 1. Corpus ingestion & frozen split verification (if not yet prepared)
    if not (data_dir / "split_manifest.json").exists():
        split_manifest = ingest_opus_corpora(data_dir, rust_bin, profile=profile, clean_cache=True)
    else:
        split_manifest = json.loads((data_dir / "split_manifest.json").read_text(encoding="utf-8"))

    # 2. Subword vocabulary training & independent tokenization evaluation
    vocab_path = models_dir / "manytongues.mtvoc"
    if not vocab_path.exists():
        subprocess.run(
            [
                str(rust_bin),
                "vocab",
                "train",
                "--corpus",
                str(data_dir / "train.jsonl"),
                "--vocab-size",
                "8192" if profile == "release" else "4096",
                "--out",
                str(vocab_path),
            ],
            check=True,
        )

    subprocess.run(
        [
            str(rust_bin),
            "vocab",
            "eval",
            "--vocab",
            str(vocab_path),
            "--corpus",
            str(data_dir / "dev.jsonl"),
            "--out",
            str(ev_dir / "vocab_eval.json"),
        ],
        check=True,
    )

    # 3. 3-seed multilingual training + bilingual baselines + .mtw export
    if not (models_dir / "manytongues_seed17.mtw").exists():
        train_summary = run_training_campaign(vocab_path, data_dir, models_dir, profile=profile)
    else:
        train_summary = json.loads((models_dir / "training_summary.json").read_text(encoding="utf-8"))

    # 4. Held-out comparison suite (3 seeds, direct vs pivot, bilingual, retrieval)
    cmp_report = run_comparison_suite(
        data_dir,
        models_dir,
        vocab_path,
        ev_dir / "comparison_report.json",
    )

    # 5. Rust binary `eval` on frozen test.jsonl + `matrix` generation + `demo`
    subprocess.run(
        [
            str(rust_bin),
            "eval",
            "--test",
            str(data_dir / "test.jsonl"),
            "--vocab",
            str(vocab_path),
            "--model",
            str(models_dir / "manytongues_seed17.mtw"),
            "--tm-corpus",
            str(data_dir / "train.jsonl"),
            "--limit",
            "400" if profile == "release" else "120",
            "--out",
            str(ev_dir / "rust_eval.json"),
        ],
        check=True,
    )

    subprocess.run(
        [
            str(rust_bin),
            "matrix",
            "--vocab",
            str(vocab_path),
            "--model",
            str(models_dir / "manytongues_seed17.mtw"),
            "--out",
            str(ev_dir / "capability_matrix.json"),
        ],
        check=True,
    )

    subprocess.run(
        [
            str(rust_bin),
            "demo",
            "--vocab",
            str(vocab_path),
            "--model",
            str(models_dir / "manytongues_seed17.mtw"),
            "--tm-corpus",
            str(data_dir / "train.jsonl"),
            "--out",
            str(ev_dir / "demo_code_switch.json"),
        ],
        check=True,
    )

    # 6. Assemble canonical EvidenceBundle & verify with Rust `verify --run-negative-controls`
    rust_eval = json.loads((ev_dir / "rust_eval.json").read_text(encoding="utf-8"))
    matrix = json.loads((ev_dir / "capability_matrix.json").read_text(encoding="utf-8"))
    examples = rust_eval["examples"]

    # Enrich matrix cells with measured per-pair metrics from rust_eval & cmp_report
    py_per_pair = cmp_report["multilingual_seeds"][0]["per_pair"] if cmp_report["multilingual_seeds"] else {}
    for cell in matrix["cells"]:
        pk = f"{cell['source']}->{cell['target']}"
        if pk in rust_eval.get("per_pair", {}):
            stats = rust_eval["per_pair"][pk]
            cell["eval_sentences"] = stats["count"]
            cell["bleu"] = stats["bleu4"]
            cell["chrf"] = stats["chrf_pp"]
            cell["numeric_preservation"] = stats["numeric_preservation"]
        elif pk in py_per_pair:
            cell["eval_sentences"] = py_per_pair[pk]["count"]
            cell["chrf"] = py_per_pair[pk]["chrf"]

    (ev_dir / "capability_matrix.json").write_text(json.dumps(matrix, indent=2), encoding="utf-8")

    git_rev = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    split_sha = hashlib.sha256((data_dir / "split_manifest.json").read_bytes()).hexdigest()

    bundle = {
        "schema_version": "manytongues.evidence.v1",
        "created_at": datetime.datetime.now(datetime.timezone.utc).isoformat().replace("+00:00", "Z"),
        "source_revision": git_rev,
        "vocab_sha256": rust_eval["vocab_sha256"],
        "model_sha256": rust_eval["model_sha256"],
        "split_manifest_sha256": split_sha,
        "leakage_checked": bool(split_manifest["leakage_checked"]),
        "claimed_bleu4": rust_eval["bleu4"],
        "claimed_chrf_pp": rust_eval["chrf_pp"],
        "claimed_numeric_preservation": rust_eval["numeric_preservation"],
        "claimed_sample_count": len(examples),
        "examples": examples,
        "matrix": matrix,
        "provenance_revisions": [],
        "bundle_sha256": "",
    }

    bundle_path = ev_dir / "evidence_bundle.json"
    bundle_path.write_text(json.dumps(bundle, indent=2), encoding="utf-8")

    # Seal bundle with Rust canonical serde_json SHA-256 digest
    subprocess.run(
        [
            str(rust_bin),
            "seal-evidence",
            "--bundle",
            str(bundle_path),
        ],
        check=True,
    )

    # Run Rust independent verifier + 5 semantic negative controls
    verify_out = ev_dir / "verification_report.json"
    subprocess.run(
        [
            str(rust_bin),
            "verify",
            "--evidence",
            str(bundle_path),
            "--run-negative-controls",
            "--out",
            str(verify_out),
        ],
        check=True,
    )

    latest_link = ROOT / "evidence" / "runs" / "latest"
    if latest_link.exists() or latest_link.is_symlink():
        latest_link.unlink()
    latest_link.symlink_to(ev_dir)

    return {
        "run_id": run_id,
        "evidence_dir": str(ev_dir),
        "verification_report": json.loads(verify_out.read_text(encoding="utf-8")),
        "train_summary": train_summary,
    }
