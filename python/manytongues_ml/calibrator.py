"""Confidence calibration (Platt logistic regression and isotonic binning) for Quality Estimation."""

from __future__ import annotations

import math
from dataclasses import dataclass
from typing import Dict, List, Tuple


@dataclass
class PlattParams:
    slope: float
    bias: float


def fit_platt_scaling(
    raw_confs: List[float],
    target_qualities: List[float],
    steps: int = 250,
    lr: float = 0.08,
) -> PlattParams:
    """Fits logistic Platt parameters `(slope, bias)` minimizing binary cross-entropy."""
    if not raw_confs or len(raw_confs) != len(target_qualities):
        return PlattParams(slope=2.4, bias=-0.9)

    slope = 1.5
    bias = -0.2
    n = float(len(raw_confs))

    for _ in range(steps):
        g_s = 0.0
        g_b = 0.0
        for x, y in zip(raw_confs, target_qualities):
            x_c = min(0.999, max(0.001, x))
            y_c = min(1.0, max(0.0, y))
            z = slope * x_c + bias
            p = 1.0 / (1.0 + math.exp(-max(-20.0, min(20.0, z))))
            diff = p - y_c
            g_s += diff * x_c
            g_b += diff
        slope -= lr * (g_s / n)
        bias -= lr * (g_b / n)

    return PlattParams(slope=round(slope, 6), bias=round(bias, 6))


def compute_ece_and_brier(
    probs: List[float],
    targets: List[float],
    num_bins: int = 5,
) -> Dict[str, float]:
    if not probs:
        return {"ece": 0.0, "brier": 0.0}
    bins = max(2, num_bins)
    counts = [0] * bins
    sum_p = [0.0] * bins
    sum_t = [0.0] * bins
    brier = 0.0
    for p, t in zip(probs, targets):
        pc = min(1.0, max(0.0, p))
        tc = min(1.0, max(0.0, t))
        b = min(bins - 1, int(pc * bins))
        counts[b] += 1
        sum_p[b] += pc
        sum_t[b] += tc
        brier += (pc - tc) ** 2
    n = float(len(probs))
    ece = 0.0
    for b in range(bins):
        if counts[b] > 0:
            ece += (counts[b] / n) * abs((sum_p[b] / counts[b]) - (sum_t[b] / counts[b]))
    return {"ece": round(ece, 5), "brier": round(brier / n, 5)}
