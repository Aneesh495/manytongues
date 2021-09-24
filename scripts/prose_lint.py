#!/usr/bin/env python3
"""Verify public documentation prose hygiene for ManyTongues."""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

FORBIDDEN_PATTERNS = [
    (re.compile(r"\u2014"), "em dash character is forbidden in public prose"),
    (re.compile(r"\b(?:synergy|leverage|world-class|cutting-edge|state-of-the-art|best-in-class|revolutionary|groundbreaking|unrivaled|unmatched|seamless|seamlessly)\b", re.IGNORECASE), "unsupported superlative or marketing term"),
    (re.compile(r"\b(?:sloc|lines of code|commit count|commits required|portfolio|hiring|recruiter|career|curriculum vitae)\b", re.IGNORECASE), "career or private ledger term in public prose"),
]

TARGET_GLOBS = [
    "README.md",
    "docs/**/*.md",
]


def main() -> int:
    violations: list[str] = []
    for pattern in TARGET_GLOBS:
        for path in sorted(ROOT.glob(pattern)):
            rel = path.relative_to(ROOT)
            text = path.read_text(encoding="utf-8")
            for lineno, line in enumerate(text.splitlines(), start=1):
                for regex, reason in FORBIDDEN_PATTERNS:
                    if regex.search(line):
                        violations.append(f"{rel}:{lineno}: {reason}: {line.strip()[:120]}")
    if violations:
        print("Prose lint failures:", file=sys.stderr)
        for v in violations:
            print(f"  {v}", file=sys.stderr)
        return 1
    print("prose_lint: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
