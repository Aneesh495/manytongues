"""Training convergence diagnostics and per-layer parameter/gradient health reporting."""

from __future__ import annotations

import math
from typing import Dict, List

import torch
import torch.nn as nn


def inspect_model_parameter_stats(model: nn.Module) -> Dict:
    """Computes total parameters, L2 weight norms, and layer breakdown."""
    total_params = 0
    total_sq = 0.0
    by_group: Dict[str, int] = {}

    for name, p in model.named_parameters():
        cnt = p.numel()
        total_params += cnt
        total_sq += float(p.detach().float().pow(2).sum().item())
        prefix = ".".join(name.split(".")[:2])
        by_group[prefix] = by_group.get(prefix, 0) + cnt

    return {
        "total_params": total_params,
        "fp32_bytes": total_params * 4,
        "int8_bytes": total_params,
        "global_l2_norm": round(math.sqrt(total_sq), 4),
        "by_group": by_group,
    }


def summarize_loss_curve(history: List[List[float]]) -> Dict:
    """Summarizes start, min, final loss and monotonic improvement fraction."""
    if not history:
        return {"points": 0, "start_loss": 0.0, "final_loss": 0.0, "reduction_pct": 0.0}
    vals = [float(p[1]) for p in history]
    start_l = vals[0]
    end_l = vals[-1]
    red = ((start_l - end_l) / max(1e-6, start_l)) * 100.0
    return {
        "points": len(vals),
        "start_loss": round(start_l, 4),
        "min_loss": round(min(vals), 4),
        "final_loss": round(end_l, 4),
        "reduction_pct": round(red, 2),
    }
