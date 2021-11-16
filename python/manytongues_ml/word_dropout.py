"""Subword regularization, source word dropout, and label-smoothed sequence loss."""

from __future__ import annotations

import random
from typing import List

import torch
import torch.nn as nn
import torch.nn.functional as F


def apply_word_dropout(
    token_ids: List[int],
    unk_id: int,
    protected_prefix_len: int = 5,
    drop_prob: float = 0.08,
    rng: random.Random | None = None,
) -> List[int]:
    """Randomly masks non-control source subwords with `<unk>` during training regularization."""
    if drop_prob <= 0.0 or len(token_ids) <= protected_prefix_len + 1:
        return token_ids
    r = rng or random
    out = list(token_ids)
    for i in range(protected_prefix_len, len(out) - 1):
        if r.random() < drop_prob:
            out[i] = unk_id
    return out


class LabelSmoothedCrossEntropy(nn.Module):
    """Explicit label-smoothed NLL loss ignoring PAD positions."""

    def __init__(self, pad_id: int, smoothing: float = 0.1) -> None:
        super().__init__()
        self.pad_id = pad_id
        self.smoothing = smoothing

    def forward(self, logits: torch.Tensor, target: torch.Tensor) -> torch.Tensor:
        vocab_size = logits.size(-1)
        log_probs = F.log_softmax(logits.view(-1, vocab_size), dim=-1)
        flat_tgt = target.view(-1)
        non_pad = flat_tgt.ne(self.pad_id)
        if non_pad.sum() == 0:
            return logits.sum() * 0.0

        active_lp = log_probs[non_pad]
        active_tgt = flat_tgt[non_pad]
        nll = -active_lp.gather(dim=-1, index=active_tgt.unsqueeze(1)).squeeze(1)
        smooth_loss = -active_lp.mean(dim=-1)
        loss = (1.0 - self.smoothing) * nll + self.smoothing * smooth_loss
        return loss.mean()
