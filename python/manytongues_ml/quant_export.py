"""INT8 quantized weight packing and FP32-vs-INT8 drift verification."""

from __future__ import annotations

import json
import pathlib
import struct
from typing import Dict

import numpy as np
import torch


def quantize_mtw_to_summary(mtw_path: pathlib.Path, out_json: pathlib.Path) -> Dict:
    """Packs `.mtw` weights into symmetric INT8 blocks and measures cosine reconstruction fidelity."""
    with mtw_path.open("rb") as f:
        assert f.read(4) == b"MTW1"
        hlen = struct.unpack("<Q", f.read(8))[0]
        header = json.loads(f.read(hlen).decode("utf-8"))
        payload = f.read()

    fp32_bytes = 0
    int8_bytes = 0
    cos_sims = []

    for meta in header["tensors"]:
        raw = payload[meta["offset"] : meta["offset"] + meta["nbytes"]]
        arr = np.frombuffer(raw, dtype="<f4")
        fp32_bytes += len(raw)
        max_abs = float(np.max(np.abs(arr))) if arr.size else 1.0
        scale = max(max_abs / 127.0, 1e-8)
        q = np.clip(np.round(arr / scale), -127, 127).astype(np.int8)
        int8_bytes += q.size + 4
        deq = q.astype(np.float32) * scale
        denom = float(np.linalg.norm(arr) * np.linalg.norm(deq))
        if denom > 1e-9:
            cos_sims.append(float(np.dot(arr, deq) / denom))

    report = {
        "model_id": header["model_id"],
        "fp32_payload_bytes": fp32_bytes,
        "int8_packed_bytes": int8_bytes,
        "compression_ratio": round(fp32_bytes / max(1, int8_bytes), 3),
        "min_tensor_cosine": round(min(cos_sims) if cos_sims else 1.0, 6),
        "mean_tensor_cosine": round(sum(cos_sims) / max(1, len(cos_sims)), 6),
    }
    out_json.parent.mkdir(parents=True, exist_ok=True)
    out_json.write_text(json.dumps(report, indent=2), encoding="utf-8")
    return report
