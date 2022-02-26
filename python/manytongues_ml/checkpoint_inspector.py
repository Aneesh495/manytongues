"""Binary `.mtw` checkpoint inspector auditing header geometry, SHA-256 payload digest,
layer L2/max norms, and numerical stability across exported PyTorch weights."""

from __future__ import annotations

import hashlib
import json
import math
import pathlib
import struct
from typing import Dict, List

import numpy as np


def inspect_mtw_checkpoint(mtw_path: pathlib.Path) -> Dict:
    """Loads `.mtw` binary header and payload, validates SHA-256, and profiles every tensor."""
    with mtw_path.open("rb") as f:
        magic = f.read(4)
        if magic != b"MTW1":
            raise ValueError(f"Invalid magic header {magic!r} in {mtw_path}")
        header_len = struct.unpack("<Q", f.read(8))[0]
        header = json.loads(f.read(header_len).decode("utf-8"))
        payload = f.read()

    actual_sha = hashlib.sha256(payload).hexdigest()
    expected_sha = header.get("payload_sha256", "")
    sha_ok = actual_sha == expected_sha

    tensor_stats: List[Dict] = []
    total_params = 0
    all_finite = True

    for meta in header.get("tensors", []):
        off = int(meta["offset"])
        nbytes = int(meta["nbytes"])
        shape = list(meta["shape"])
        arr = np.frombuffer(payload[off : off + nbytes], dtype="<f4").reshape(shape)
        finite = bool(np.all(np.isfinite(arr)))
        if not finite:
            all_finite = False
        n = int(arr.size)
        total_params += n
        l2 = float(np.sqrt(np.sum(arr.astype(np.float64) ** 2)))
        max_abs = float(np.max(np.abs(arr))) if n > 0 else 0.0
        mean_abs = float(np.mean(np.abs(arr))) if n > 0 else 0.0
        tensor_stats.append(
            {
                "name": meta["name"],
                "shape": shape,
                "params": n,
                "l2_norm": round(l2, 4),
                "mean_abs": round(mean_abs, 6),
                "max_abs": round(max_abs, 5),
                "finite": finite,
            }
        )

    return {
        "model_id": header.get("model_id"),
        "seed": header.get("seed"),
        "trained_steps": header.get("trained_steps"),
        "payload_sha256": actual_sha,
        "sha_valid": sha_ok,
        "all_finite": all_finite,
        "total_params": total_params,
        "tensor_count": len(tensor_stats),
        "config": header.get("config"),
        "tensors": tensor_stats,
    }
