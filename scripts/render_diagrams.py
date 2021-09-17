#!/usr/bin/env python3
"""Renders all Graphviz `.dot` diagrams under `diagrams/` into `.svg` files."""

from __future__ import annotations

import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DIAGRAMS_DIR = ROOT / "diagrams"


def main() -> int:
    dot_bin = shutil.which("dot")
    if not dot_bin:
        print("Graphviz `dot` not found on PATH", file=sys.stderr)
        return 1
    dots = sorted(DIAGRAMS_DIR.glob("*.dot"))
    if not dots:
        print("No .dot diagrams found", file=sys.stderr)
        return 1
    for dot_path in dots:
        svg_path = dot_path.with_suffix(".svg")
        subprocess.run([dot_bin, "-Tsvg", str(dot_path), "-o", str(svg_path)], check=True)
        print(f"Rendered {svg_path.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
