"""Runtime memory, disk budget, and throughput profiler enforcing the 5 GB local ceiling."""

from __future__ import annotations

import os
import pathlib
import resource
from typing import Dict

MAX_PROJECT_BYTES = 5_000_000_000


def measure_project_storage_bytes(root: pathlib.Path) -> Dict[str, int]:
    """Walks the workspace and reports attributed footprint in bytes."""
    total = 0
    by_top: Dict[str, int] = {}
    for dirpath, _, filenames in os.walk(root):
        rel = pathlib.Path(dirpath).relative_to(root)
        top = rel.parts[0] if rel.parts else "."
        for fn in filenames:
            fp = pathlib.Path(dirpath) / fn
            try:
                sz = fp.lstat().st_size
            except OSError:
                sz = 0
            total += sz
            by_top[top] = by_top.get(top, 0) + sz
    return {
        "total_bytes": total,
        "budget_bytes": MAX_PROJECT_BYTES,
        "within_budget": int(total <= MAX_PROJECT_BYTES),
        "breakdown": by_top,
    }


def current_peak_rss_bytes() -> int:
    usage = resource.getrusage(resource.RUSAGE_SELF)
    # On macOS ru_maxrss is in bytes; on Linux it is kilobytes
    if os.uname().sysname == "Darwin":
        return int(usage.ru_maxrss)
    return int(usage.ru_maxrss * 1024)
