"""Batched PyTorch beam search decoder with length penalty, no-repeat n-gram blocking,
and step-level entropy/margin diagnostics for research comparison."""

from __future__ import annotations

import math
from dataclasses import dataclass, field
from typing import Dict, List, Optional, Sequence, Set, Tuple

import torch
import torch.nn.functional as F

from manytongues_ml.model import ManyTonguesTransformer


@dataclass
class BeamHypothesisTrace:
    tokens: List[int]
    raw_log_prob: float
    normalized_score: float
    mean_entropy: float
    mean_margin: float
    blocked_ngram_hits: int


@dataclass
class BeamDecodeBatchResult:
    best_sequences: List[List[int]]
    confidences: List[float]
    traces: List[BeamHypothesisTrace] = field(default_factory=list)


def _banned_ngram_tokens(history: Sequence[int], ngram_size: int) -> Set[int]:
    """Returns next-token IDs that would create a duplicate n-gram in `history`."""
    if ngram_size <= 1 or len(history) < ngram_size - 1:
        return set()
    prefix_len = ngram_size - 1
    current_prefix = tuple(history[-prefix_len:])
    banned: Set[int] = set()
    for i in range(len(history) - ngram_size + 1):
        if tuple(history[i : i + prefix_len]) == current_prefix:
            banned.add(int(history[i + prefix_len]))
    return banned


@torch.no_grad()
def beam_search_decode(
    model: ManyTonguesTransformer,
    src_ids: torch.Tensor,
    bos_prefix: List[int],
    eos_id: int,
    beam_size: int = 4,
    max_steps: int = 96,
    length_penalty: float = 0.75,
    no_repeat_ngram_size: int = 3,
    min_steps: int = 2,
) -> BeamDecodeBatchResult:
    """Runs constrained autoregressive beam search per batch row using shared encoder state."""
    model.eval()
    beam_k = max(1, beam_size)
    enc_out, src_pad_mask = model.encode(src_ids)
    bsz = src_ids.shape[0]
    prefix_len = len(bos_prefix)

    best_sequences: List[List[int]] = []
    confidences: List[float] = []
    traces: List[BeamHypothesisTrace] = []

    for row in range(bsz):
        row_enc = enc_out[row : row + 1]
        row_mask = src_pad_mask[row : row + 1]

        # Each beam state: (token_list, raw_lp, entropies, margins, blocked_hits, finished)
        beams: List[Tuple[List[int], float, List[float], List[float], int, bool]] = [
            (list(bos_prefix), 0.0, [], [], 0, False)
        ]

        for step in range(max_steps):
            active_indices = [idx for idx, b in enumerate(beams) if not b[5]]
            if not active_indices:
                break

            active_seqs = torch.tensor(
                [beams[idx][0] for idx in active_indices],
                device=src_ids.device,
                dtype=torch.long,
            )
            rep_enc = row_enc.expand(len(active_indices), -1, -1)
            rep_mask = row_mask.expand(len(active_indices), -1)
            logits = model.decode_logits(active_seqs, rep_enc, rep_mask)[:, -1, :]
            logits[:, model.pad_id] = -1e9
            if step < min_steps:
                logits[:, eos_id] = -1e9

            # Apply no-repeat n-gram blocking
            blocked_per_active: List[int] = [0] * len(active_indices)
            if no_repeat_ngram_size >= 2:
                for local_i, b_idx in enumerate(active_indices):
                    gen_tail = beams[b_idx][0][prefix_len:]
                    banned = _banned_ngram_tokens(gen_tail, no_repeat_ngram_size)
                    if banned:
                        blocked_per_active[local_i] = len(banned)
                        for tok_id in banned:
                            if tok_id != eos_id:
                                logits[local_i, tok_id] = -1e9

            log_probs = F.log_softmax(logits, dim=-1)
            probs = log_probs.exp()
            entropy_vec = -(probs * log_probs.clamp(min=-30.0)).sum(dim=-1)

            top_vals, top_ids = log_probs.topk(k=min(beam_k + 2, log_probs.shape[-1]), dim=-1)

            candidates: List[Tuple[float, List[int], float, List[float], List[float], int, bool]] = []
            for idx, b in enumerate(beams):
                if b[5]:
                    norm = b[1] / (((5.0 + max(1, len(b[0]) - prefix_len)) / 6.0) ** length_penalty)
                    candidates.append((norm, b[0], b[1], b[2], b[3], b[4], True))

            for local_i, b_idx in enumerate(active_indices):
                seq, raw_lp, ents, margs, bhits, _ = beams[b_idx]
                ent_val = float(entropy_vec[local_i].item())
                t0 = float(top_vals[local_i, 0].item())
                t1 = float(top_vals[local_i, 1].item()) if top_vals.shape[1] > 1 else t0 - 1.0
                margin = max(0.0, t0 - t1)

                for k_i in range(top_vals.shape[1]):
                    cand_tok = int(top_ids[local_i, k_i].item())
                    cand_lp = float(top_vals[local_i, k_i].item())
                    new_seq = seq + [cand_tok]
                    new_lp = raw_lp + cand_lp
                    gen_len = max(1, len(new_seq) - prefix_len)
                    norm_score = new_lp / (((5.0 + gen_len) / 6.0) ** length_penalty)
                    is_fin = cand_tok == eos_id
                    candidates.append(
                        (
                            norm_score,
                            new_seq,
                            new_lp,
                            ents + [ent_val],
                            margs + [margin],
                            bhits + blocked_per_active[local_i],
                            is_fin,
                        )
                    )

            candidates.sort(key=lambda c: c[0], reverse=True)
            beams = [(c[1], c[2], c[3], c[4], c[5], c[6]) for c in candidates[:beam_k]]
            if all(b[5] for b in beams):
                break

        # Select highest length-normalized hypothesis
        scored_final = []
        for seq, raw_lp, ents, margs, bhits, _ in beams:
            gen = seq[prefix_len:]
            if eos_id in gen:
                gen = gen[: gen.index(eos_id)]
            norm_s = raw_lp / (((5.0 + max(1, len(gen))) / 6.0) ** length_penalty)
            scored_final.append((norm_s, gen, raw_lp, ents, margs, bhits))
        scored_final.sort(key=lambda x: x[0], reverse=True)

        best = scored_final[0]
        gen_tokens = best[1]
        mean_lp = best[2] / max(1, len(gen_tokens))
        conf = float(max(0.05, min(0.98, math.exp(mean_lp * 0.45))))

        best_sequences.append(gen_tokens)
        confidences.append(conf)
        traces.append(
            BeamHypothesisTrace(
                tokens=gen_tokens,
                raw_log_prob=float(best[2]),
                normalized_score=float(best[0]),
                mean_entropy=float(sum(best[3]) / max(1, len(best[3]))),
                mean_margin=float(sum(best[4]) / max(1, len(best[4]))),
                blocked_ngram_hits=int(best[5]),
            )
        )

    return BeamDecodeBatchResult(
        best_sequences=best_sequences,
        confidences=confidences,
        traces=traces,
    )


def score_length_penalty_grid(
    model: ManyTonguesTransformer,
    src_ids: torch.Tensor,
    bos_prefix: List[int],
    eos_id: int,
    alphas: Sequence[float] = (0.4, 0.75, 1.1),
) -> Dict[float, float]:
    """Evaluates mean generated token count sensitivity across beam length-penalty alpha values."""
    out: Dict[float, float] = {}
    for alpha in alphas:
        res = beam_search_decode(
            model,
            src_ids,
            bos_prefix=bos_prefix,
            eos_id=eos_id,
            beam_size=3,
            max_steps=48,
            length_penalty=alpha,
        )
        avg_len = sum(len(s) for s in res.best_sequences) / max(1, len(res.best_sequences))
        out[float(alpha)] = float(avg_len)
    return out
