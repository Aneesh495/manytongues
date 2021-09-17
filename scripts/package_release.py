#!/usr/bin/env python3
"""Packages redistributable release archives, SHA-256 manifests, and acceptance evidence."""

from __future__ import annotations

import argparse
import hashlib
import json
import pathlib
import shutil
import subprocess
import tarfile

ROOT = pathlib.Path(__file__).resolve().parent.parent


def sha256_file(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--tag", default="v0.1.0")
    parser.add_argument("--target", default="macos-arm64")
    parser.add_argument("--out-dir", type=pathlib.Path, default=ROOT / "dist")
    args = parser.parse_args()

    out_dir = args.out_dir
    out_dir.mkdir(parents=True, exist_ok=True)
    rust_bin = ROOT / "target" / "release" / "manytongues"
    if not rust_bin.exists():
        raise FileNotFoundError(f"Release binary not found at {rust_bin}")

    git_sha = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()

    # Bundle 1: Runnable binary + Web UI dist + docs
    bundle_name = f"manytongues-{args.tag}-{args.target}.tar.gz"
    bundle_path = out_dir / bundle_name
    with tarfile.open(bundle_path, "w:gz") as tf:
        tf.add(rust_bin, arcname="bin/manytongues")
        tf.add(ROOT / "LICENSE", arcname="LICENSE")
        tf.add(ROOT / "README.md", arcname="README.md")
        web_dist = ROOT / "web" / "dist"
        if web_dist.exists():
            tf.add(web_dist, arcname="web/dist")

    # Bundle 2: Weights + Vocab (when present locally)
    artifacts = [bundle_path]
    mtvoc = ROOT / "models" / "manytongues.mtvoc"
    mtw = ROOT / "models" / "manytongues_seed17.mtw"
    if mtvoc.exists() and mtw.exists():
        weights_tar = out_dir / f"manytongues-weights-{args.tag}.tar.gz"
        with tarfile.open(weights_tar, "w:gz") as tf:
            tf.add(mtvoc, arcname="models/manytongues.mtvoc")
            tf.add(mtw, arcname="models/manytongues_seed17.mtw")
            if (ROOT / "models" / "training_summary.json").exists():
                tf.add(ROOT / "models" / "training_summary.json", arcname="models/training_summary.json")
        artifacts.append(weights_tar)

    # Copy redistributable acceptance evidence if available
    latest_ev = ROOT / "evidence" / "runs" / "latest"
    if latest_ev.exists():
        ev_bundle = out_dir / f"manytongues-acceptance-evidence-{args.tag}.tar.gz"
        with tarfile.open(ev_bundle, "w:gz") as tf:
            for name in (
                "verification_report.json",
                "capability_matrix.json",
                "comparison_report.json",
                "vocab_eval.json",
                "demo_code_switch.json",
            ):
                p = latest_ev / name
                if p.exists():
                    tf.add(p, arcname=f"evidence/{name}")
        artifacts.append(ev_bundle)

    # SHA-256 manifest
    manifest_lines = []
    manifest_json = {
        "tag": args.tag,
        "target": args.target,
        "source_sha": git_sha,
        "assets": [],
    }
    for art in artifacts:
        digest = sha256_file(art)
        manifest_lines.append(f"{digest}  {art.name}")
        manifest_json["assets"].append(
            {"filename": art.name, "bytes": art.stat().st_size, "sha256": digest}
        )

    sums_path = out_dir / f"manytongues-{args.tag}-{args.target}-SHA256SUMS.txt"
    sums_path.write_text("\n".join(manifest_lines) + "\n", encoding="utf-8")
    (out_dir / f"manytongues-{args.tag}-{args.target}-manifest.json").write_text(
        json.dumps(manifest_json, indent=2), encoding="utf-8"
    )

    notes = (
        f"# ManyTongues {args.tag}\n\n"
        f"- Verified source commit: `{git_sha}`\n"
        f"- Target artifact: `{args.target}`\n\n"
        "## Checksums\n\n```text\n" + "\n".join(manifest_lines) + "\n```\n"
    )
    (out_dir / "RELEASE_NOTES.md").write_text(notes, encoding="utf-8")
    print(json.dumps(manifest_json, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
