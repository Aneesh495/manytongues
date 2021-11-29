"""Learning rate, multilingual temperature sampling, and domain mixing schedulers."""

from __future__ import annotations

import math
from typing import Dict


def cosine_warmup_lr(step: int, warmup_steps: int, total_steps: int, base_lr: float, min_ratio: float = 0.08) -> float:
    if step <= warmup_steps:
        return base_lr * (step / max(1, warmup_steps))
    progress = (step - warmup_steps) / max(1, total_steps - warmup_steps)
    scale = max(min_ratio, 0.5 * (1.0 + math.cos(math.pi * progress)))
    return base_lr * scale


def noam_lr(step: int, d_model: int, warmup_steps: int) -> float:
    s = max(1, step)
    return (d_model ** -0.5) * min(s ** -0.5, s * (warmup_steps ** -1.5))


def annealed_sampling_probs(pair_counts: Dict[str, int], progress: float, t_start: float = 1.0, t_end: float = 2.5) -> Dict[str, float]:
    """Computes temperature-annealed multilingual pair probabilities `p_l ~ |D_l|^(1/T)`."""
    t = t_start + max(0.0, min(1.0, progress)) * (t_end - t_start)
    weights = {k: max(1, c) ** (1.0 / t) for k, c in pair_counts.items()}
    total = sum(weights.values()) or 1.0
    return {k: w / total for k, w in weights.items()}
