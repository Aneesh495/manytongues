#!/usr/bin/env python3
"""Environment and storage budget health check for ManyTongues."""

from __future__ import annotations

import json
import pathlib
import shutil
import subprocess
import sys

from manytongues_ml.profiler import measure_project_storage_bytes

ROOT = pathlib.Path(__file__).resolve().parent.parent


def main() -> int:
    rust_bin = ROOT / "target" / "release" / "manytongues"
    storage = measure_project_storage_bytes(ROOT)
    info = {
        "python": sys.version.split()[0],
        "cargo": shutil.which("cargo"),
        "dot": shutil.which("dot"),
        "node": shutil.which("node"),
        "rust_release_bin": str(rust_bin),
        "rust_release_exists": rust_bin.exists(),
        "storage_bytes": storage["total_bytes"],
        "storage_within_5gb_budget": bool(storage["within_budget"]),
    }
    if rust_bin.exists():
        args = [str(rust_bin), "doctor"]
        if (ROOT / "models" / "manytongues.mtvoc").exists():
            args += ["--vocab", str(ROOT / "models" / "manytongues.mtvoc")]
        if (ROOT / "models" / "manytongues_seed17.mtw").exists():
            args += ["--model", str(ROOT / "models" / "manytongues_seed17.mtw")]
        proc = subprocess.run(args, capture_output=True, text=True, check=True)
        info["rust_doctor"] = json.loads(proc.stdout)
    print(json.dumps(info, indent=2))
    return 0 if info["storage_within_5gb_budget"] else 1


if __name__ == "__main__":
    sys.exit(main())
