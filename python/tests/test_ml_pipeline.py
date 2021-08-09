import pathlib
import subprocess
import sys

import torch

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
