#!/usr/bin/env python3
"""Measure tracked substantive original production SLOC against private ledger exclusions."""

from __future__ import annotations

import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

PROD_PREFIXES = ("crates/", "python/manytongues_ml/", "web/src/", "scripts/")
PROD_EXTS = {".rs", ".py", ".ts", ".tsx", ".css", ".html"}
EXCLUDE_PARTS = ("/tests/", "/test/", ".test.", "__pycache__", "node_modules", "/dist/", "/target/")


def is_production_source(rel: str) -> bool:
    if not rel.startswith(PROD_PREFIXES):
        return False
    p = pathlib.Path(rel)
    if p.suffix not in PROD_EXTS:
        return False
    norm = "/" + rel
    for part in EXCLUDE_PARTS:
        if part in norm:
            return False
    return True


def count_nonempty_lines(path: pathlib.Path) -> int:
    count = 0
    for line in path.read_text(encoding="utf-8", errors="ignore").splitlines():
        if line.strip():
            count += 1
    return count


def main() -> int:
    out = subprocess.check_output(["git", "ls-files"], cwd=ROOT, text=True)
    by_area: dict[str, int] = {}
    total = 0
    for rel in out.splitlines():
        if not is_production_source(rel):
            continue
        area = rel.split("/")[0]
        if area == "crates":
            area = "/".join(rel.split("/")[:2])
        lines = count_nonempty_lines(ROOT / rel)
        by_area[area] = by_area.get(area, 0) + lines
        total += lines

    for area in sorted(by_area):
        print(f"  {area:<32} {by_area[area]:>7}")
    print(f"  {'TOTAL_SUBSTANTIVE_PROD':<32} {total:>7}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
