"""End-to-end cryptographic provenance chain audit linking `.mtvoc`,
`split_manifest.json`, `.mtw` checkpoints, and `evidence_bundle.json` SHA-256 digests."""

from __future__ import annotations

import hashlib
import json
import pathlib
from typing import Dict

from manytongues_ml.checkpoint_inspector import inspect_mtw_checkpoint
from manytongues_ml.vocab import load_vocab


def _sha256_file(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        while chunk := f.read(65536):
            h.update(chunk)
    return h.hexdigest()


def verify_release_provenance_chain(root: pathlib.Path, run_id: str = "latest") -> Dict:
    """Verifies canonical SHA-256 cross-links between corpus splits, vocab, model, and evidence bundle."""
    ev_dir = root / "evidence" / "runs" / run_id
    bundle_path = ev_dir / "evidence_bundle.json"
    verify_path = ev_dir / "verification_report.json"
    vocab_path = root / "models" / "manytongues.mtvoc"
    model_path = root / "models" / "manytongues_seed17.mtw"
    manifest_path = root / "data" / "processed" / "split_manifest.json"

    for p in (bundle_path, verify_path, vocab_path, model_path, manifest_path):
        if not p.exists():
            raise FileNotFoundError(f"Required release artifact missing: {p}")

    bundle = json.loads(bundle_path.read_text(encoding="utf-8"))
    ver = json.loads(verify_path.read_text(encoding="utf-8"))
    vocab_data = load_vocab(vocab_path)
    mtw_info = inspect_mtw_checkpoint(model_path)

    actual_manifest_sha = _sha256_file(manifest_path)
    actual_vocab_sha = vocab_data.sha256
    actual_model_sha = str(mtw_info["payload_sha256"])

    mismatches = []
    if not mtw_info.get("sha_valid"):
        mismatches.append("mtw internal payload_sha256 mismatch")
    if bundle.get("split_manifest_sha256") != actual_manifest_sha:
        mismatches.append("split_manifest_sha256 mismatch")
    if bundle.get("vocab_sha256") != actual_vocab_sha:
        mismatches.append("vocab_sha256 mismatch")
    if bundle.get("model_sha256") != actual_model_sha:
        mismatches.append("model_sha256 mismatch")
    if not bundle.get("leakage_checked"):
        mismatches.append("leakage_checked is false")
    if not ver.get("verification", {}).get("verified"):
        mismatches.append("Rust verifier did not report verified=true")

    controls = ver.get("negative_controls", [])
    rejected = sum(1 for c in controls if c.get("verifier_rejected"))
    if rejected < 5:
        mismatches.append(f"Only {rejected}/5 semantic negative controls rejected")

    return {
        "provenance_verified": len(mismatches) == 0,
        "run_id": run_id,
        "bundle_sha256": bundle.get("bundle_sha256"),
        "model_sha256": actual_model_sha,
        "vocab_sha256": actual_vocab_sha,
        "split_manifest_sha256": actual_manifest_sha,
        "negative_controls_rejected": rejected,
        "mismatches": mismatches,
    }
