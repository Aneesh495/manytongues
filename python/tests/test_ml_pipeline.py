import pathlib
import subprocess
import sys

import torch

from manytongues_ml.beam_py import beam_search_decode
from manytongues_ml.checkpoint_inspector import inspect_mtw_checkpoint
from manytongues_ml.curriculum_sampler import CurriculumPairSampler, compute_pair_sampling_probs
from manytongues_ml.error_analysis import analyze_error_slices
from manytongues_ml.model import ManyTonguesTransformer, ModelConfig, export_mtw
from manytongues_ml.vocab import UnigramTokenizer, load_vocab


def test_python_rust_vocab_and_mtw_roundtrip(tmp_path: pathlib.Path) -> None:
    cfg = ModelConfig(
        seed=7,
        d_model=32,
        n_heads=4,
        n_encoder_layers=2,
        n_decoder_layers=2,
        d_ff=64,
        vocab_size=512,
        total_steps=5,
        batch_size=4,
    )
    model = ManyTonguesTransformer(cfg)
    src = torch.randint(6, 100, (2, 8))
    tgt = torch.randint(6, 100, (2, 6))
    logits = model(src, tgt)
    assert logits.shape == (2, 6, 512)

    mtw_path = tmp_path / "py_export.mtw"
    sha = export_mtw(model, mtw_path, "test-py-export", "vsha", "ssha", 5)
    assert len(sha) == 64

    inspected = inspect_mtw_checkpoint(mtw_path)
    assert inspected["sha_valid"] is True
    assert inspected["all_finite"] is True
    assert inspected["total_params"] > 0

    # Verify Rust CLI loads Python-exported `.mtw` seamlessly
    root = pathlib.Path(__file__).resolve().parents[2]
    rust_bin = root / "target" / "debug" / "manytongues"
    if rust_bin.exists():
        proc = subprocess.run(
            [str(rust_bin), "doctor", "--model", str(mtw_path)],
            check=True,
            capture_output=True,
            text=True,
        )
        assert sha in proc.stdout


def test_beam_search_decode_and_error_slices() -> None:
    cfg = ModelConfig(
        seed=11,
        d_model=32,
        n_heads=4,
        n_encoder_layers=2,
        n_decoder_layers=2,
        d_ff=64,
        vocab_size=256,
        total_steps=4,
        batch_size=2,
    )
    model = ManyTonguesTransformer(cfg)
    src = torch.randint(6, 100, (2, 7))
    beam_res = beam_search_decode(
        model,
        src,
        bos_prefix=[2],
        eos_id=3,
        beam_size=2,
        max_steps=8,
        length_penalty=0.75,
        no_repeat_ngram_size=3,
    )
    assert len(beam_res.best_sequences) == 2
    assert len(beam_res.traces) == 2
    assert all(0.0 < c <= 1.0 for c in beam_res.confidences)

    sample_examples = [
        {
            "id": "ex1",
            "source_lang": "eng_Latn",
            "target_lang": "fra_Latn",
            "source_text": "NovaCore reduces latency by 34.5%",
            "hypothesis_text": "NovaCore réduit la latence de 34.5%",
            "reference_text": "NovaCore réduit la latence de 34.5%",
        },
        {
            "id": "ex2",
            "source_lang": "fra_Latn",
            "target_lang": "rus_Cyrl",
            "source_text": "All 12 partitions run smoothly without drift across endpoints",
            "hypothesis_text": "Все 12 разделов работают",
            "reference_text": "Все 12 разделов работают плавно",
        },
    ]
    slices = analyze_error_slices(sample_examples)
    assert slices["total_examples"] == 2
    assert len(slices["by_script_pair"]) == 2

    sched_early = compute_pair_sampling_probs({"a": 1000, "b": 100}, step=0, total_steps=100)
    sched_late = compute_pair_sampling_probs({"a": 1000, "b": 100}, step=100, total_steps=100)
    assert sched_late.pair_probabilities["b"] > sched_early.pair_probabilities["b"]

    sampler = CurriculumPairSampler(
        {"eng_Latn->fra_Latn": sample_examples[:1], "fra_Latn->rus_Cyrl": sample_examples[1:]},
        total_steps=10,
        seed=42,
    )
    batch = sampler.sample_batch(step=5, batch_size=4)
    assert len(batch) == 4
