"""Scheduled temperature-annealed & curriculum-paced multilingual sampling
scheduler balancing high-resource and low-resource pairs across training steps."""

from __future__ import annotations

import math
import random
from dataclasses import dataclass
from typing import Dict, List, Sequence, Tuple


@dataclass
class SamplingScheduleStats:
    step: int
    total_steps: int
    temperature: float
    pair_probabilities: Dict[str, float]


def compute_pair_sampling_probs(
    pair_counts: Dict[str, int],
    step: int,
    total_steps: int,
    t_start: float = 1.0,
    t_end: float = 2.5,
) -> SamplingScheduleStats:
    """Computes temperature-annealed sampling distribution p_i ~ (N_i)^(1/T(step))."""
    progress = min(1.0, max(0.0, step / max(1, total_steps)))
    temp = t_start + (t_end - t_start) * progress
    inv_t = 1.0 / max(1e-3, temp)

    total_n = max(1, sum(pair_counts.values()))
    weights: Dict[str, float] = {}
    for pair, cnt in pair_counts.items():
        freq = max(1, cnt) / total_n
        weights[pair] = freq ** inv_t

    norm = max(1e-12, sum(weights.values()))
    probs = {p: w / norm for p, w in sorted(weights.items())}
    return SamplingScheduleStats(
        step=step,
        total_steps=total_steps,
        temperature=round(temp, 4),
        pair_probabilities=probs,
    )


class CurriculumPairSampler:
    """Reproducible seeded batch-record sampler combining temperature annealing with
    progressive sequence-length curriculum pacing."""

    def __init__(
        self,
        records_by_pair: Dict[str, List[Dict]],
        total_steps: int,
        seed: int = 17,
        t_start: float = 1.0,
        t_end: float = 2.5,
    ) -> None:
        self.rng = random.Random(seed)
        self.total_steps = max(1, total_steps)
        self.t_start = t_start
        self.t_end = t_end

        self.pairs: List[str] = sorted(records_by_pair.keys())
        self.pair_records: Dict[str, List[Dict]] = {}
        for pair in self.pairs:
            # Sort each pair bucket by total character complexity for smooth curriculum
            sorted_rows = sorted(
                records_by_pair[pair],
                key=lambda r: len(r.get("source_text", "")) + len(r.get("target_text", "")),
            )
            self.pair_records[pair] = sorted_rows
        self.pair_counts = {p: len(self.pair_records[p]) for p in self.pairs}

    def sample_batch(self, step: int, batch_size: int) -> List[Dict]:
        """Samples `batch_size` parallel examples conditioned on curriculum progress & T(step)."""
        if not self.pairs:
            return []
        stats = compute_pair_sampling_probs(
            self.pair_counts,
            step=step,
            total_steps=self.total_steps,
            t_start=self.t_start,
            t_end=self.t_end,
        )
        progress = min(1.0, max(0.0, step / self.total_steps))
        # Open full difficulty tail cleanly by 40% into training
        curriculum_frac = min(1.0, 0.35 + 0.65 * (progress / 0.40))

        weights = [stats.pair_probabilities[p] for p in self.pairs]
        chosen_pairs = self.rng.choices(self.pairs, weights=weights, k=batch_size)
        batch: List[Dict] = []
        for pair in chosen_pairs:
            rows = self.pair_records[pair]
            if not rows:
                continue
            cap = max(1, min(len(rows), math.ceil(len(rows) * curriculum_frac)))
            batch.append(rows[self.rng.randrange(cap)])
        return batch
