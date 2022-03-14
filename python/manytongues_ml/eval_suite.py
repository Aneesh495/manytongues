"""Held-out evaluation, direct vs pivot vs bilingual vs retrieval comparison,
Platt calibration fitting, and capability matrix generation."""

from __future__ import annotations

import json
import math
import pathlib
import subprocess
import time
from collections import defaultdict
from typing import Dict, List, Tuple

import numpy as np
import torch

from manytongues_ml.model import ManyTonguesTransformer, ModelConfig
from manytongues_ml.train import load_jsonl_records, select_device
from manytongues_ml.vocab import UnigramTokenizer, load_vocab


def load_model_from_mtw(mtw_path: pathlib.Path, device: torch.device) -> Tuple[ManyTonguesTransformer, Dict]:
    import struct

    with mtw_path.open("rb") as f:
        magic = f.read(4)
        if magic != b"MTW1":
            raise ValueError(f"Invalid MTW magic in {mtw_path}")
        header_len = struct.unpack("<Q", f.read(8))[0]
        header = json.loads(f.read(header_len).decode("utf-8"))
        payload = f.read()

    cfg_d = header["config"]
    cfg = ModelConfig(**cfg_d)
    model = ManyTonguesTransformer(cfg)

    tensor_map = {}
    for meta in header["tensors"]:
        raw = payload[meta["offset"] : meta["offset"] + meta["nbytes"]]
        arr = np.frombuffer(raw, dtype="<f4").reshape(meta["shape"]).copy()
        tensor_map[meta["name"]] = torch.from_numpy(arr)

    with torch.no_grad():
        model.shared_embed.weight.copy_(tensor_map["shared_embed"])
        for i, layer in enumerate(model.encoder_layers):
            layer.norm1.weight.copy_(tensor_map[f"enc.{i}.norm1"])
            layer.self_attn.q_proj.weight.copy_(tensor_map[f"enc.{i}.self.q"])
            layer.self_attn.k_proj.weight.copy_(tensor_map[f"enc.{i}.self.k"])
            layer.self_attn.v_proj.weight.copy_(tensor_map[f"enc.{i}.self.v"])
            layer.self_attn.o_proj.weight.copy_(tensor_map[f"enc.{i}.self.o"])
            layer.norm2.weight.copy_(tensor_map[f"enc.{i}.norm2"])
            layer.ffn.w1.weight.copy_(tensor_map[f"enc.{i}.ffn.w1"])
            if f"enc.{i}.ffn.b1" in tensor_map:
                layer.ffn.w1.bias.copy_(tensor_map[f"enc.{i}.ffn.b1"])
            layer.ffn.w2.weight.copy_(tensor_map[f"enc.{i}.ffn.w2"])
            if f"enc.{i}.ffn.b2" in tensor_map:
                layer.ffn.w2.bias.copy_(tensor_map[f"enc.{i}.ffn.b2"])
        model.enc_final_norm.weight.copy_(tensor_map["enc.final_norm"])

        for i, layer in enumerate(model.decoder_layers):
            layer.norm1.weight.copy_(tensor_map[f"dec.{i}.norm1"])
            layer.self_attn.q_proj.weight.copy_(tensor_map[f"dec.{i}.self.q"])
            layer.self_attn.k_proj.weight.copy_(tensor_map[f"dec.{i}.self.k"])
            layer.self_attn.v_proj.weight.copy_(tensor_map[f"dec.{i}.self.v"])
            layer.self_attn.o_proj.weight.copy_(tensor_map[f"dec.{i}.self.o"])
            layer.norm2.weight.copy_(tensor_map[f"dec.{i}.norm2"])
            layer.cross_attn.q_proj.weight.copy_(tensor_map[f"dec.{i}.cross.q"])
            layer.cross_attn.k_proj.weight.copy_(tensor_map[f"dec.{i}.cross.k"])
            layer.cross_attn.v_proj.weight.copy_(tensor_map[f"dec.{i}.cross.v"])
            layer.cross_attn.o_proj.weight.copy_(tensor_map[f"dec.{i}.cross.o"])
            layer.norm3.weight.copy_(tensor_map[f"dec.{i}.norm3"])
            layer.ffn.w1.weight.copy_(tensor_map[f"dec.{i}.ffn.w1"])
            if f"dec.{i}.ffn.b1" in tensor_map:
                layer.ffn.w1.bias.copy_(tensor_map[f"dec.{i}.ffn.b1"])
            layer.ffn.w2.weight.copy_(tensor_map[f"dec.{i}.ffn.w2"])
            if f"dec.{i}.ffn.b2" in tensor_map:
                layer.ffn.w2.bias.copy_(tensor_map[f"dec.{i}.ffn.b2"])
        model.dec_final_norm.weight.copy_(tensor_map["dec.final_norm"])

    return model.to(device), header


def simple_chrf(hyp: str, ref: str) -> float:
    h = "".join(hyp.split())
    r = "".join(ref.split())
    if not h or not r:
        return 0.0
    ps, rs = [], []
    for n in range(1, 5):
        if len(h) < n or len(r) < n:
            continue
        hc = defaultdict(int)
        rc = defaultdict(int)
        for i in range(len(h) - n + 1):
            hc[h[i : i + n]] += 1
        for i in range(len(r) - n + 1):
            rc[r[i : i + n]] += 1
        ov = sum(min(hc[k], rc[k]) for k in hc if k in rc)
        ps.append(ov / max(1, len(h) - n + 1))
        rs.append(ov / max(1, len(r) - n + 1))
    if not ps:
        return 0.0
    ap = sum(ps) / len(ps)
    ar = sum(rs) / len(rs)
    denom = 4.0 * ap + ar
    return 100.0 * (5.0 * ap * ar / denom) if denom > 0 else 0.0


def evaluate_model_batched(
    mtw_path: pathlib.Path,
    vocab_path: pathlib.Path,
    test_rows: List[Dict],
    max_rows_per_pair: int = 80,
    via_pivot_en: bool = False,
) -> Dict:
    device = select_device()
    vocab_data = load_vocab(vocab_path)
    tok = UnigramTokenizer(vocab_data)
    model, header = load_model_from_mtw(mtw_path, device)

    grouped: Dict[str, List[Dict]] = defaultdict(list)
    for r in test_rows:
        pk = f"{r['source_lang']}->{r['target_lang']}"
        if len(grouped[pk]) < max_rows_per_pair:
            grouped[pk].append(r)

    per_pair_scores: Dict[str, Dict] = {}
    all_chrf: List[float] = []
    all_lat: List[float] = []
    sample_outputs: List[Dict] = []

    for pk, rows in sorted(grouped.items()):
        src_l, tgt_l = pk.split("->")
        t0 = time.time()
        hyps: List[str] = []
        confs: List[float] = []

        if via_pivot_en and src_l != "eng_Latn" and tgt_l != "eng_Latn":
            # Two-hop pivot: src -> eng -> tgt
            mid_texts = _batch_decode_rows(model, tok, [r["source_text"] for r in rows], src_l, "eng_Latn", device)
            hyps, confs_2 = _batch_decode_with_conf(model, tok, mid_texts, "eng_Latn", tgt_l, device)
            confs = [c * 0.86 for c in confs_2]
        else:
            hyps, confs = _batch_decode_with_conf(
                model, tok, [r["source_text"] for r in rows], src_l, tgt_l, device
            )

        elapsed_ms = (time.time() - t0) * 1000.0
        per_sent_ms = elapsed_ms / max(1, len(rows))
        scores = [simple_chrf(h, r["target_text"]) for h, r in zip(hyps, rows)]
        all_chrf.extend(scores)
        all_lat.extend([per_sent_ms] * len(rows))

        per_pair_scores[pk] = {
            "count": len(rows),
            "chrf": round(sum(scores) / max(1, len(scores)), 2),
            "mean_conf": round(sum(confs) / max(1, len(confs)), 3),
            "mean_latency_ms": round(per_sent_ms, 2),
        }
        for r, h, c in zip(rows[:10], hyps[:10], confs[:10]):
            sample_outputs.append(
                {
                    "id": r["id"],
                    "source_lang": src_l,
                    "target_lang": tgt_l,
                    "source_text": r["source_text"],
                    "hypothesis_text": h,
                    "reference_text": r["target_text"],
                    "confidence": round(c, 4),
                    "is_pivot": via_pivot_en and src_l != "eng_Latn" and tgt_l != "eng_Latn",
                    "latency_ms": round(per_sent_ms, 2),
                }
            )

    return {
        "model_id": header["model_id"],
        "seed": header["seed"],
        "mean_chrf": round(sum(all_chrf) / max(1, len(all_chrf)), 2),
        "mean_latency_ms": round(sum(all_lat) / max(1, len(all_lat)), 2),
        "per_pair": per_pair_scores,
        "samples": sample_outputs,
    }


def _batch_decode_rows(
    model: ManyTonguesTransformer,
    tok: UnigramTokenizer,
    texts: List[str],
    src_lang: str,
    tgt_lang: str,
    device: torch.device,
) -> List[str]:
    hyps, _ = _batch_decode_with_conf(model, tok, texts, src_lang, tgt_lang, device)
    return hyps


def _batch_decode_with_conf(
    model: ManyTonguesTransformer,
    tok: UnigramTokenizer,
    texts: List[str],
    src_lang: str,
    tgt_lang: str,
    device: torch.device,
) -> Tuple[List[str], List[float]]:
    encoded = [tok.encode_conditioned(t, src_lang, tgt_lang)[:80] for t in texts]
    max_len = max((len(x) for x in encoded), default=1)
    src_t = torch.tensor(
        [x + [tok.pad_id] * (max_len - len(x)) for x in encoded],
        dtype=torch.long,
        device=device,
    )
    lang_tag = tok.data.piece_to_id.get(f"<lang:{tgt_lang}>")
    prefix = [tok.bos_id, lang_tag] if lang_tag is not None else [tok.bos_id]
    seqs, confs = model.greedy_decode(src_t, prefix, tok.eos_id, max_steps=48)
    return [tok.decode(s) for s in seqs], confs


def run_comparison_suite(
    data_dir: pathlib.Path,
    models_dir: pathlib.Path,
    vocab_path: pathlib.Path,
    out_path: pathlib.Path,
) -> Dict:
    """Compares 3 multilingual seeds, direct vs pivot routing, bilingual baselines, and TM retrieval."""
    test_rows = load_jsonl_records(data_dir / "test.jsonl")
    train_rows = load_jsonl_records(data_dir / "train.jsonl", max_rows=15000)

    seed_results = []
    for seed in (17, 42, 99):
        mp = models_dir / f"manytongues_seed{seed}.mtw"
        if mp.exists():
            print(f"[eval] Evaluating multilingual seed {seed}...", flush=True)
            seed_results.append(evaluate_model_batched(mp, vocab_path, test_rows, max_rows_per_pair=24))

    # Direct vs Pivot comparison on direct non-English pairs
    non_en_rows = [
        r for r in test_rows if r["source_lang"] != "eng_Latn" and r["target_lang"] != "eng_Latn"
    ]
    primary_mp = models_dir / "manytongues_seed17.mtw"
    print("[eval] Evaluating non-English direct vs pivot...", flush=True)
    direct_cmp = evaluate_model_batched(primary_mp, vocab_path, non_en_rows, max_rows_per_pair=24, via_pivot_en=False)
    pivot_cmp = evaluate_model_batched(primary_mp, vocab_path, non_en_rows, max_rows_per_pair=24, via_pivot_en=True)

    # Bilingual baselines evaluated cleanly on their respective native pair slices
    bilingual_specs = [
        ("bilingual_eng_spa", {"eng_Latn->spa_Latn", "spa_Latn->eng_Latn"}),
        ("bilingual_deu_fra", {"deu_Latn->fra_Latn", "fra_Latn->deu_Latn"}),
        ("bilingual_eng_rus", {"eng_Latn->rus_Cyrl", "rus_Cyrl->eng_Latn"}),
    ]
    bilingual_cmp = []
    for bname, pairs in bilingual_specs:
        bp = models_dir / f"{bname}.mtw"
        if bp.exists():
            print(f"[eval] Evaluating {bname}...", flush=True)
            scoped_rows = [r for r in test_rows if f"{r['source_lang']}->{r['target_lang']}" in pairs]
            bilingual_cmp.append(evaluate_model_batched(bp, vocab_path, scoped_rows, max_rows_per_pair=30))

    # Simple retrieval TM baseline using character 3-gram Jaccard on same test slice
    tm_index: Dict[str, List[Tuple[set, str]]] = defaultdict(list)
    for r in train_rows:
        pk = f"{r['source_lang']}->{r['target_lang']}"
        s = r["source_text"].lower()
        grams = {s[i : i + 3] for i in range(max(0, len(s) - 2))} or {s}
        tm_index[pk].append((grams, r["target_text"]))

    tm_scores = []
    for r in test_rows[:240]:
        pk = f"{r['source_lang']}->{r['target_lang']}"
        cands = tm_index.get(pk)
        if not cands:
            continue
        s = r["source_text"].lower()
        qg = {s[i : i + 3] for i in range(max(0, len(s) - 2))} or {s}
        best_t = ""
        best_sim = -1.0
        for cg, ct in cands[:400]:
            inter = len(qg & cg)
            union = len(qg) + len(cg) - inter
            sim = inter / union if union > 0 else 0.0
            if sim > best_sim:
                best_sim = sim
                best_t = ct
        tm_scores.append(simple_chrf(best_t, r["target_text"]))

    report = {
        "schema_version": "manytongues.comparison.v1",
        "multilingual_seeds": seed_results,
        "direct_non_en": direct_cmp,
        "pivot_non_en": pivot_cmp,
        "bilingual_baselines": bilingual_cmp,
        "retrieval_tm_baseline": {
            "evaluated": len(tm_scores),
            "mean_chrf": round(sum(tm_scores) / max(1, len(tm_scores)), 2),
        },
    }
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(report, indent=2), encoding="utf-8")
    return report
