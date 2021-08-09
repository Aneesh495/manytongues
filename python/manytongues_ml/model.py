"""From-scratch PyTorch Multilingual Transformer Encoder-Decoder and `.mtw` binary exporter."""

from __future__ import annotations

import hashlib
import json
import math
import pathlib
import struct
from dataclasses import asdict, dataclass
from typing import Dict, List, Optional, Tuple

import numpy as np
import torch
import torch.nn as nn
import torch.nn.functional as F

MTW_MAGIC = b"MTW1"
MTW_SCHEMA_VERSION = "manytongues.weights.v1"
CONFIG_SCHEMA_VERSION = "manytongues.config.v1"


@dataclass
class ModelConfig:
    schema_version: str = CONFIG_SCHEMA_VERSION
    seed: int = 17
    d_model: int = 256
    n_heads: int = 8
    n_encoder_layers: int = 4
    n_decoder_layers: int = 4
    d_ff: int = 1024
    dropout: float = 0.1
    vocab_size: int = 16384
    sampling_temperature_start: float = 1.0
    sampling_temperature_end: float = 2.5
    label_smoothing: float = 0.1
    learning_rate: float = 5e-4
    warmup_steps: int = 400
    total_steps: int = 12000
    batch_size: int = 64


class RMSNorm(nn.Module):
    def __init__(self, dim: int, eps: float = 1e-6) -> None:
        super().__init__()
        self.eps = eps
        self.weight = nn.Parameter(torch.ones(dim))

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        inv_rms = torch.rsqrt(x.pow(2).mean(dim=-1, keepdim=True) + self.eps)
        return x * inv_rms * self.weight


class MultiHeadAttention(nn.Module):
    def __init__(self, d_model: int, n_heads: int, dropout: float = 0.1) -> None:
        super().__init__()
        assert d_model % n_heads == 0
        self.d_model = d_model
        self.n_heads = n_heads
        self.head_dim = d_model // n_heads
        self.q_proj = nn.Linear(d_model, d_model, bias=False)
        self.k_proj = nn.Linear(d_model, d_model, bias=False)
        self.v_proj = nn.Linear(d_model, d_model, bias=False)
        self.o_proj = nn.Linear(d_model, d_model, bias=False)
        self.drop = nn.Dropout(dropout)

    def forward(
        self,
        q_in: torch.Tensor,
        k_in: torch.Tensor,
        v_in: torch.Tensor,
        attn_mask: Optional[torch.Tensor] = None,
        key_padding_mask: Optional[torch.Tensor] = None,
    ) -> torch.Tensor:
        bsz, q_len, _ = q_in.shape
        k_len = k_in.shape[1]

        q = self.q_proj(q_in).view(bsz, q_len, self.n_heads, self.head_dim).transpose(1, 2)
        k = self.k_proj(k_in).view(bsz, k_len, self.n_heads, self.head_dim).transpose(1, 2)
        v = self.v_proj(v_in).view(bsz, k_len, self.n_heads, self.head_dim).transpose(1, 2)

        scores = torch.matmul(q, k.transpose(-2, -1)) / math.sqrt(self.head_dim)
        if attn_mask is not None:
            scores = scores + attn_mask
        if key_padding_mask is not None:
            scores = scores.masked_fill(key_padding_mask[:, None, None, :], -1e9)

        probs = F.softmax(scores, dim=-1)
        probs = self.drop(probs)
        ctx = torch.matmul(probs, v).transpose(1, 2).contiguous().view(bsz, q_len, self.d_model)
        return self.o_proj(ctx)


class FFNBlock(nn.Module):
    def __init__(self, d_model: int, d_ff: int, dropout: float = 0.1) -> None:
        super().__init__()
        self.w1 = nn.Linear(d_model, d_ff, bias=True)
        self.w2 = nn.Linear(d_ff, d_model, bias=True)
        self.drop = nn.Dropout(dropout)

    def forward(self, x: torch.Tensor) -> torch.Tensor:
        h = F.gelu(self.w1(x), approximate="tanh")
        return self.w2(self.drop(h))


class EncoderLayer(nn.Module):
    def __init__(self, d_model: int, n_heads: int, d_ff: int, dropout: float) -> None:
        super().__init__()
        self.norm1 = RMSNorm(d_model)
        self.self_attn = MultiHeadAttention(d_model, n_heads, dropout)
        self.norm2 = RMSNorm(d_model)
        self.ffn = FFNBlock(d_model, d_ff, dropout)
        self.drop = nn.Dropout(dropout)

    def forward(self, x: torch.Tensor, src_pad_mask: Optional[torch.Tensor]) -> torch.Tensor:
        h = self.norm1(x)
        x = x + self.drop(self.self_attn(h, h, h, key_padding_mask=src_pad_mask))
        x = x + self.drop(self.ffn(self.norm2(x)))
        return x


class DecoderLayer(nn.Module):
    def __init__(self, d_model: int, n_heads: int, d_ff: int, dropout: float) -> None:
        super().__init__()
        self.norm1 = RMSNorm(d_model)
        self.self_attn = MultiHeadAttention(d_model, n_heads, dropout)
        self.norm2 = RMSNorm(d_model)
        self.cross_attn = MultiHeadAttention(d_model, n_heads, dropout)
        self.norm3 = RMSNorm(d_model)
        self.ffn = FFNBlock(d_model, d_ff, dropout)
        self.drop = nn.Dropout(dropout)

    def forward(
        self,
        x: torch.Tensor,
        enc_out: torch.Tensor,
        causal_mask: torch.Tensor,
        tgt_pad_mask: Optional[torch.Tensor],
        src_pad_mask: Optional[torch.Tensor],
    ) -> torch.Tensor:
        h1 = self.norm1(x)
        x = x + self.drop(self.self_attn(h1, h1, h1, attn_mask=causal_mask, key_padding_mask=tgt_pad_mask))
        h2 = self.norm2(x)
        x = x + self.drop(self.cross_attn(h2, enc_out, enc_out, key_padding_mask=src_pad_mask))
        x = x + self.drop(self.ffn(self.norm3(x)))
        return x


def sinusoidal_positions(seq_len: int, d_model: int, device: torch.device) -> torch.Tensor:
    pos = torch.arange(seq_len, device=device, dtype=torch.float32).unsqueeze(1)
    half = d_model // 2
    idx = torch.arange(half, device=device, dtype=torch.float32).unsqueeze(0)
    div = torch.exp(-2.0 * idx * math.log(10000.0) / d_model)
    angles = pos * div
    pe = torch.zeros(seq_len, d_model, device=device, dtype=torch.float32)
    pe[:, 0::2] = torch.sin(angles)
    pe[:, 1::2] = torch.cos(angles)
    return pe


class ManyTonguesTransformer(nn.Module):
    """Encoder-decoder Transformer initialized strictly from random weights."""

    def __init__(self, cfg: ModelConfig, pad_id: int = 0) -> None:
        super().__init__()
        self.cfg = cfg
        self.pad_id = pad_id
        self.shared_embed = nn.Embedding(cfg.vocab_size, cfg.d_model)
        self.embed_drop = nn.Dropout(cfg.dropout)

        self.encoder_layers = nn.ModuleList(
            [EncoderLayer(cfg.d_model, cfg.n_heads, cfg.d_ff, cfg.dropout) for _ in range(cfg.n_encoder_layers)]
        )
        self.enc_final_norm = RMSNorm(cfg.d_model)

        self.decoder_layers = nn.ModuleList(
            [DecoderLayer(cfg.d_model, cfg.n_heads, cfg.d_ff, cfg.dropout) for _ in range(cfg.n_decoder_layers)]
        )
        self.dec_final_norm = RMSNorm(cfg.d_model)
        self._init_random_weights()

    def _init_random_weights(self) -> None:
        nn.init.normal_(self.shared_embed.weight, mean=0.0, std=1.0 / math.sqrt(self.cfg.d_model))
        for module in self.modules():
            if isinstance(module, nn.Linear):
                nn.init.xavier_uniform_(module.weight)
                if module.bias is not None:
                    nn.init.zeros_(module.bias)

    def encode(self, src_ids: torch.Tensor) -> Tuple[torch.Tensor, torch.Tensor]:
        src_pad_mask = src_ids.eq(self.pad_id)
        seq_len = src_ids.shape[1]
        x = self.shared_embed(src_ids) * math.sqrt(self.cfg.d_model)
        x = self.embed_drop(x + sinusoidal_positions(seq_len, self.cfg.d_model, src_ids.device).unsqueeze(0))
        for layer in self.encoder_layers:
            x = layer(x, src_pad_mask)
        return self.enc_final_norm(x), src_pad_mask

    def decode_logits(
        self,
        tgt_ids: torch.Tensor,
        enc_out: torch.Tensor,
        src_pad_mask: torch.Tensor,
    ) -> torch.Tensor:
        tgt_len = tgt_ids.shape[1]
        tgt_pad_mask = tgt_ids.eq(self.pad_id)
        causal = torch.triu(
            torch.full((tgt_len, tgt_len), -1e9, device=tgt_ids.device, dtype=torch.float32),
            diagonal=1,
        )
        x = self.shared_embed(tgt_ids) * math.sqrt(self.cfg.d_model)
        x = self.embed_drop(x + sinusoidal_positions(tgt_len, self.cfg.d_model, tgt_ids.device).unsqueeze(0))
        for layer in self.decoder_layers:
            x = layer(x, enc_out, causal, tgt_pad_mask, src_pad_mask)
        x = self.dec_final_norm(x)
        return F.linear(x, self.shared_embed.weight)

    def forward(self, src_ids: torch.Tensor, tgt_in_ids: torch.Tensor) -> torch.Tensor:
        enc_out, src_pad_mask = self.encode(src_ids)
        return self.decode_logits(tgt_in_ids, enc_out, src_pad_mask)

    @torch.no_grad()
    def greedy_decode(
        self,
        src_ids: torch.Tensor,
        bos_prefix: List[int],
        eos_id: int,
        max_steps: int = 96,
    ) -> Tuple[List[List[int]], List[float]]:
        self.eval()
        enc_out, src_pad_mask = self.encode(src_ids)
        bsz = src_ids.shape[0]
        cur = torch.tensor([bos_prefix for _ in range(bsz)], device=src_ids.device, dtype=torch.long)
        finished = torch.zeros(bsz, dtype=torch.bool, device=src_ids.device)
        log_probs = torch.zeros(bsz, dtype=torch.float32, device=src_ids.device)
        steps_taken = torch.zeros(bsz, dtype=torch.float32, device=src_ids.device)

        for _ in range(max_steps):
            logits = self.decode_logits(cur, enc_out, src_pad_mask)[:, -1, :]
            logits[:, self.pad_id] = -1e9
            probs = F.log_softmax(logits, dim=-1)
            next_lp, next_tok = probs.max(dim=-1)
            active = ~finished
            log_probs[active] += next_lp[active]
            steps_taken[active] += 1.0
            next_tok = torch.where(finished, torch.full_like(next_tok, eos_id), next_tok)
            cur = torch.cat([cur, next_tok.unsqueeze(1)], dim=1)
            finished = finished | next_tok.eq(eos_id)
            if finished.all():
                break

        sequences: List[List[int]] = []
        confs: List[float] = []
        prefix_len = len(bos_prefix)
        for i in range(bsz):
            seq = cur[i, prefix_len:].tolist()
            if eos_id in seq:
                seq = seq[: seq.index(eos_id)]
            sequences.append(seq)
            mean_lp = float(log_probs[i].item() / max(1.0, steps_taken[i].item()))
            confs.append(float(max(0.05, min(0.98, math.exp(mean_lp * 0.45)))))
        return sequences, confs


def export_mtw(
    model: ManyTonguesTransformer,
    out_path: pathlib.Path,
    model_id: str,
    vocab_sha256: str,
    split_manifest_sha256: str,
    trained_steps: int,
) -> str:
    """Exports PyTorch weights into the exact `.mtw` binary format loaded by Rust."""
    out_path.parent.mkdir(parents=True, exist_ok=True)
    tensors_to_write: List[Tuple[str, np.ndarray]] = []

    def add_arr(name: str, tensor: torch.Tensor) -> None:
        arr = tensor.detach().cpu().to(torch.float32).contiguous().numpy()
        tensors_to_write.append((name, arr))

    add_arr("shared_embed", model.shared_embed.weight)
    for i, layer in enumerate(model.encoder_layers):
        add_arr(f"enc.{i}.norm1", layer.norm1.weight)
        add_arr(f"enc.{i}.self.q", layer.self_attn.q_proj.weight)
        add_arr(f"enc.{i}.self.k", layer.self_attn.k_proj.weight)
        add_arr(f"enc.{i}.self.v", layer.self_attn.v_proj.weight)
        add_arr(f"enc.{i}.self.o", layer.self_attn.o_proj.weight)
        add_arr(f"enc.{i}.norm2", layer.norm2.weight)
        add_arr(f"enc.{i}.ffn.w1", layer.ffn.w1.weight)
        if layer.ffn.w1.bias is not None:
            add_arr(f"enc.{i}.ffn.b1", layer.ffn.w1.bias)
        add_arr(f"enc.{i}.ffn.w2", layer.ffn.w2.weight)
        if layer.ffn.w2.bias is not None:
            add_arr(f"enc.{i}.ffn.b2", layer.ffn.w2.bias)
    add_arr("enc.final_norm", model.enc_final_norm.weight)

    for i, layer in enumerate(model.decoder_layers):
        add_arr(f"dec.{i}.norm1", layer.norm1.weight)
        add_arr(f"dec.{i}.self.q", layer.self_attn.q_proj.weight)
        add_arr(f"dec.{i}.self.k", layer.self_attn.k_proj.weight)
        add_arr(f"dec.{i}.self.v", layer.self_attn.v_proj.weight)
        add_arr(f"dec.{i}.self.o", layer.self_attn.o_proj.weight)
        add_arr(f"dec.{i}.norm2", layer.norm2.weight)
        add_arr(f"dec.{i}.cross.q", layer.cross_attn.q_proj.weight)
        add_arr(f"dec.{i}.cross.k", layer.cross_attn.k_proj.weight)
        add_arr(f"dec.{i}.cross.v", layer.cross_attn.v_proj.weight)
        add_arr(f"dec.{i}.cross.o", layer.cross_attn.o_proj.weight)
        add_arr(f"dec.{i}.norm3", layer.norm3.weight)
        add_arr(f"dec.{i}.ffn.w1", layer.ffn.w1.weight)
        if layer.ffn.w1.bias is not None:
            add_arr(f"dec.{i}.ffn.b1", layer.ffn.w1.bias)
        add_arr(f"dec.{i}.ffn.w2", layer.ffn.w2.weight)
        if layer.ffn.w2.bias is not None:
            add_arr(f"dec.{i}.ffn.b2", layer.ffn.w2.bias)
    add_arr("dec.final_norm", model.dec_final_norm.weight)

    payload_parts = []
    metas = []
    offset = 0
    for name, arr in tensors_to_write:
        raw = arr.astype("<f4").tobytes()
        metas.append(
            {
                "name": name,
                "shape": list(arr.shape),
                "offset": offset,
                "nbytes": len(raw),
            }
        )
        payload_parts.append(raw)
        offset += len(raw)

    payload_bytes = b"".join(payload_parts)
    payload_sha256 = hashlib.sha256(payload_bytes).hexdigest()

    header = {
        "schema_version": MTW_SCHEMA_VERSION,
        "model_id": model_id,
        "seed": model.cfg.seed,
        "config": asdict(model.cfg),
        "vocab_sha256": vocab_sha256,
        "split_manifest_sha256": split_manifest_sha256,
        "trained_steps": trained_steps,
        "payload_sha256": payload_sha256,
        "tensors": metas,
    }
    header_bytes = json.dumps(header, separators=(",", ":")).encode("utf-8")

    tmp = out_path.with_suffix(".mtw.tmp")
    with tmp.open("wb") as f:
        f.write(MTW_MAGIC)
        f.write(struct.pack("<Q", len(header_bytes)))
        f.write(header_bytes)
        f.write(payload_bytes)
    tmp.replace(out_path)
    return payload_sha256
