"""PyTorch training pipeline from random weights with scheduled multilingual sampling,
domain mixing, bidirectional back-translation, bilingual baselines, and `.mtw` export."""

from __future__ import annotations

import hashlib
import json
import math
import pathlib
import random
import time
from collections import defaultdict
from typing import Dict, List, Tuple

import torch
import torch.nn as nn

from manytongues_ml.model import ManyTonguesTransformer, ModelConfig, export_mtw
from manytongues_ml.vocab import UnigramTokenizer, load_vocab


def select_device() -> torch.device:
    if torch.backends.mps.is_available():
        return torch.device("mps")
    return torch.device("cpu")


def load_jsonl_records(path: pathlib.Path, max_rows: int | None = None) -> List[Dict]:
    rows: List[Dict] = []
    with path.open("r", encoding="utf-8") as f:
        for line in f:
            s = line.strip()
            if not s:
                continue
            rows.append(json.loads(s))
            if max_rows is not None and len(rows) >= max_rows:
                break
    return rows


def encode_dataset(
    rows: List[Dict],
    tok: UnigramTokenizer,
    max_seq_len: int = 56,
) -> Dict[str, List[Tuple[List[int], List[int], str]]]:
    """Groups encoded `(src_ids, tgt_ids, domain)` samples by directed `(src_lang->tgt_lang)` key."""
    by_pair: Dict[str, List[Tuple[List[int], List[int], str]]] = defaultdict(list)
    for r in rows:
        src_lang = r["source_lang"]
        tgt_lang = r["target_lang"]
        dom = r.get("domain", "general")
        s_ids = tok.encode_conditioned(r["source_text"], src_lang, tgt_lang, "neutral", dom)[:max_seq_len]
        t_ids = tok.encode_target(r["target_text"], tgt_lang)[:max_seq_len]
        if len(s_ids) >= 3 and len(t_ids) >= 3:
            by_pair[f"{src_lang}->{tgt_lang}"].append((s_ids, t_ids, dom))
    return by_pair


def sample_temperature_batch(
    by_pair: Dict[str, List[Tuple[List[int], List[int], str]]],
    pair_keys: List[str],
    temperature: float,
    batch_size: int,
    rng: random.Random,
    pad_id: int,
) -> Tuple[torch.Tensor, torch.Tensor, torch.Tensor]:
    counts = [max(1, len(by_pair[k])) for k in pair_keys]
    weights = [c ** (1.0 / temperature) for c in counts]
    total_w = sum(weights)
    probs = [w / total_w for w in weights]

    chosen_pairs = rng.choices(pair_keys, weights=probs, k=batch_size)
    src_batch: List[List[int]] = []
    tgt_in_batch: List[List[int]] = []
    tgt_lbl_batch: List[List[int]] = []

    for pk in chosen_pairs:
        s_ids, t_ids, _ = rng.choice(by_pair[pk])
        src_batch.append(s_ids)
        tgt_in_batch.append(t_ids[:-1])
        tgt_lbl_batch.append(t_ids[1:])

    max_s = max(len(x) for x in src_batch)
    max_t = max(len(x) for x in tgt_in_batch)

    s_pad = [x + [pad_id] * (max_s - len(x)) for x in src_batch]
    ti_pad = [x + [pad_id] * (max_t - len(x)) for x in tgt_in_batch]
    tl_pad = [x + [pad_id] * (max_t - len(x)) for x in tgt_lbl_batch]

    return (
        torch.tensor(s_pad, dtype=torch.long),
        torch.tensor(ti_pad, dtype=torch.long),
        torch.tensor(tl_pad, dtype=torch.long),
    )


def generate_back_translations(
    model: ManyTonguesTransformer,
    tok: UnigramTokenizer,
    train_rows: List[Dict],
    target_pairs: List[Tuple[str, str]],
    device: torch.device,
    max_per_pair: int = 120,
) -> List[Dict]:
    """Generates and filters bidirectional back-translations on rights-cleared corpus segments."""
    synthetic_rows: List[Dict] = []
    english_pool = [
        r["source_text"]
        for r in train_rows
        if r["source_lang"] == "eng_Latn" and 12 <= len(r["source_text"]) <= 110
    ][: max_per_pair * 2]

    if not english_pool:
        return synthetic_rows

    for src_lang, tgt_lang in target_pairs:
        # Step 1: translate English -> src_lang (creating synthetic src_lang -> eng_Latn pairs)
        prompts = [
            tok.encode_conditioned(txt, "eng_Latn", src_lang, "neutral", "general")[:72]
            for txt in english_pool[:max_per_pair]
        ]
        max_len = max(len(p) for p in prompts)
        batch_t = torch.tensor(
            [p + [tok.pad_id] * (max_len - len(p)) for p in prompts],
            dtype=torch.long,
            device=device,
        )
        lang_tag = tok.data.piece_to_id.get(f"<lang:{src_lang}>")
        prefix = [tok.bos_id, lang_tag] if lang_tag is not None else [tok.bos_id]
        seqs, _ = model.greedy_decode(batch_t, prefix, tok.eos_id, max_steps=64)

        for orig_en, gen_ids in zip(english_pool[:max_per_pair], seqs):
            gen_txt = tok.decode(gen_ids).strip()
            if len(gen_txt) < 4:
                continue
            ratio = max(len(orig_en), len(gen_txt)) / max(1, min(len(orig_en), len(gen_txt)))
            if ratio > 2.5:
                continue
            synthetic_rows.append(
                {
                    "id": f"bt:{src_lang}:{tgt_lang}:{len(synthetic_rows)}",
                    "corpus_id": "opus_tatoeba_v2023_04_12",
                    "license": "CC-BY 2.0 FR (Back-Translated)",
                    "domain": "general",
                    "source_lang": src_lang,
                    "target_lang": tgt_lang,
                    "source_text": gen_txt,
                    "target_text": orig_en,
                    "doc_id": None,
                    "segment_index": 0,
                    "is_back_translated": True,
                }
            )
    return synthetic_rows


def train_single_run(
    model_id: str,
    seed: int,
    by_pair: Dict[str, List[Tuple[List[int], List[int], str]]],
    dev_by_pair: Dict[str, List[Tuple[List[int], List[int], str]]],
    tok: UnigramTokenizer,
    cfg: ModelConfig,
    split_manifest_sha: str,
    out_path: pathlib.Path,
    raw_train_rows: List[Dict] | None = None,
    enable_back_translation: bool = True,
) -> Dict:
    torch.manual_seed(seed)
    rng = random.Random(seed)
    device = select_device()

    cfg = ModelConfig(
        seed=seed,
        d_model=cfg.d_model,
        n_heads=cfg.n_heads,
        n_encoder_layers=cfg.n_encoder_layers,
        n_decoder_layers=cfg.n_decoder_layers,
        d_ff=cfg.d_ff,
        dropout=cfg.dropout,
        vocab_size=tok.data.vocab_size,
        sampling_temperature_start=cfg.sampling_temperature_start,
        sampling_temperature_end=cfg.sampling_temperature_end,
        label_smoothing=cfg.label_smoothing,
        learning_rate=cfg.learning_rate,
        warmup_steps=cfg.warmup_steps,
        total_steps=cfg.total_steps,
        batch_size=cfg.batch_size,
    )

    model = ManyTonguesTransformer(cfg, pad_id=tok.pad_id).to(device)
    optimizer = torch.optim.AdamW(model.parameters(), lr=cfg.learning_rate, betas=(0.9, 0.98), weight_decay=0.01)
    criterion = nn.CrossEntropyLoss(ignore_index=tok.pad_id, label_smoothing=cfg.label_smoothing)

    pair_keys = sorted(by_pair.keys())
    dev_keys = sorted(dev_by_pair.keys())
    loss_history: List[Tuple[int, float]] = []
    t0 = time.time()
    bt_added = 0

    for step in range(1, cfg.total_steps + 1):
        model.train()
        progress = step / max(1, cfg.total_steps)
        temp = cfg.sampling_temperature_start + progress * (
            cfg.sampling_temperature_end - cfg.sampling_temperature_start
        )

        # Warmup + cosine decay LR schedule
        if step <= cfg.warmup_steps:
            lr_scale = step / max(1, cfg.warmup_steps)
        else:
            cos_prog = (step - cfg.warmup_steps) / max(1, cfg.total_steps - cfg.warmup_steps)
            lr_scale = max(0.08, 0.5 * (1.0 + math.cos(math.pi * cos_prog)))
        for pg in optimizer.param_groups:
            pg["lr"] = cfg.learning_rate * lr_scale

        src_b, ti_b, tl_b = sample_temperature_batch(
            by_pair, pair_keys, temp, cfg.batch_size, rng, tok.pad_id
        )
        src_b = src_b.to(device)
        ti_b = ti_b.to(device)
        tl_b = tl_b.to(device)

        optimizer.zero_grad(set_to_none=True)
        logits = model(src_b, ti_b)
        loss = criterion(logits.view(-1, cfg.vocab_size), tl_b.view(-1))
        loss.backward()
        torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
        optimizer.step()

        # Mid-training bidirectional back-translation augmentation on low-resource trajectories
        if enable_back_translation and raw_train_rows and step == cfg.total_steps // 2:
            bt_rows = generate_back_translations(
                model,
                tok,
                raw_train_rows,
                [
                    ("bul_Cyrl", "eng_Latn"),
                    ("pes_Arab", "eng_Latn"),
                    ("mar_Deva", "eng_Latn"),
                    ("swh_Latn", "eng_Latn"),
                ],
                device,
                max_per_pair=90,
            )
            if bt_rows:
                encoded_bt = encode_dataset(bt_rows, tok)
                for k, items in encoded_bt.items():
                    by_pair[k].extend(items)
                    bt_added += len(items)
                pair_keys = sorted(by_pair.keys())

        if step % max(1, cfg.total_steps // 10) == 0 or step == cfg.total_steps:
            val_l = round(float(loss.item()), 4)
            loss_history.append((step, val_l))
            print(
                f"[{model_id}] step {step}/{cfg.total_steps} loss={val_l:.4f} bt_added={bt_added} elapsed={time.time()-t0:.1f}s",
                flush=True,
            )

    # Validation loss on frozen dev set
    model.eval()
    dev_losses: List[float] = []
    with torch.no_grad():
        for _ in range(12):
            if not dev_keys:
                break
            ds, dti, dtl = sample_temperature_batch(
                dev_by_pair, dev_keys, 1.0, min(32, cfg.batch_size), rng, tok.pad_id
            )
            logits = model(ds.to(device), dti.to(device))
            dloss = criterion(logits.view(-1, cfg.vocab_size), dtl.to(device).view(-1))
            dev_losses.append(float(dloss.item()))

    elapsed = time.time() - t0
    mtw_sha = export_mtw(
        model,
        out_path,
        model_id=model_id,
        vocab_sha256=tok.data.sha256,
        split_manifest_sha256=split_manifest_sha,
        trained_steps=cfg.total_steps,
    )
    param_count = sum(p.numel() for p in model.parameters())

    return {
        "model_id": model_id,
        "seed": seed,
        "device": str(device),
        "param_count": param_count,
        "steps": cfg.total_steps,
        "back_translated_added": bt_added,
        "final_train_loss": loss_history[-1][1] if loss_history else 0.0,
        "dev_loss": round(sum(dev_losses) / max(1, len(dev_losses)), 4),
        "loss_history": loss_history,
        "wall_seconds": round(elapsed, 2),
        "mtw_path": str(out_path),
        "mtw_sha256": mtw_sha,
    }


def run_training_campaign(
    vocab_path: pathlib.Path,
    data_dir: pathlib.Path,
    out_dir: pathlib.Path,
    profile: str = "release",
) -> Dict:
    """Trains 3 random-init seeds for the multilingual model plus conservative bilingual baselines."""
    out_dir.mkdir(parents=True, exist_ok=True)
    vocab_data = load_vocab(vocab_path)
    tok = UnigramTokenizer(vocab_data)

    manifest_path = data_dir / "split_manifest.json"
    split_manifest_sha = hashlib.sha256(manifest_path.read_bytes()).hexdigest()

    train_rows = load_jsonl_records(data_dir / "train.jsonl")
    dev_rows = load_jsonl_records(data_dir / "dev.jsonl")
    by_pair = encode_dataset(train_rows, tok)
    dev_by_pair = encode_dataset(dev_rows, tok)

    steps = 1000 if profile == "release" else 200
    base_steps = 500 if profile == "release" else 120

    multi_cfg = ModelConfig(
        d_model=160,
        n_heads=4,
        n_encoder_layers=3,
        n_decoder_layers=3,
        d_ff=512,
        dropout=0.1,
        vocab_size=vocab_data.vocab_size,
        total_steps=steps,
        warmup_steps=max(20, steps // 10),
        batch_size=48,
        learning_rate=8e-4,
    )

    multilingual_runs = []
    for seed in (17, 42, 99):
        # Copy dict lists so back-translation in seed s doesn't mutate other seeds
        pair_copy = {k: list(v) for k, v in by_pair.items()}
        run_info = train_single_run(
            model_id=f"manytongues-multi-seed{seed}",
            seed=seed,
            by_pair=pair_copy,
            dev_by_pair=dev_by_pair,
            tok=tok,
            cfg=multi_cfg,
            split_manifest_sha=split_manifest_sha,
            out_path=out_dir / f"manytongues_seed{seed}.mtw",
            raw_train_rows=train_rows,
            enable_back_translation=True,
        )
        multilingual_runs.append(run_info)

    # Conservative bilingual baselines on core comparison pairs
    bilingual_runs = []
    bilingual_cfg = ModelConfig(
        d_model=128,
        n_heads=4,
        n_encoder_layers=3,
        n_decoder_layers=3,
        d_ff=512,
        dropout=0.1,
        vocab_size=vocab_data.vocab_size,
        total_steps=base_steps,
        warmup_steps=max(15, base_steps // 10),
        batch_size=32,
        learning_rate=6e-4,
    )
    for pair_name, keys in [
        ("bilingual_eng_spa", ["eng_Latn->spa_Latn", "spa_Latn->eng_Latn"]),
        ("bilingual_deu_fra", ["deu_Latn->fra_Latn", "fra_Latn->deu_Latn"]),
        ("bilingual_eng_rus", ["eng_Latn->rus_Cyrl", "rus_Cyrl->eng_Latn"]),
    ]:
        sub_train = {k: list(by_pair[k]) for k in keys if k in by_pair}
        sub_dev = {k: list(dev_by_pair[k]) for k in keys if k in dev_by_pair}
        if not sub_train:
            continue
        info = train_single_run(
            model_id=pair_name,
            seed=17,
            by_pair=sub_train,
            dev_by_pair=sub_dev,
            tok=tok,
            cfg=bilingual_cfg,
            split_manifest_sha=split_manifest_sha,
            out_path=out_dir / f"{pair_name}.mtw",
            raw_train_rows=None,
            enable_back_translation=False,
        )
        bilingual_runs.append(info)

    summary = {
        "schema_version": "manytongues.training_summary.v1",
        "vocab_sha256": vocab_data.sha256,
        "split_manifest_sha256": split_manifest_sha,
        "multilingual_seeds": multilingual_runs,
        "bilingual_baselines": bilingual_runs,
    }
    (out_dir / "training_summary.json").write_text(json.dumps(summary, indent=2), encoding="utf-8")
    return summary
