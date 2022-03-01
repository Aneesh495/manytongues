"""Independent Python-side `.mtvoc` tokenization health audit across held-out
dev/test/unseen JSONL splits measuring fertility, <unk>, and round-trip parity."""

from __future__ import annotations

import json
import pathlib
from collections import defaultdict
from typing import Dict, List

from manytongues_ml.vocab import load_vocab


def audit_vocab_on_splits(
    vocab_path: pathlib.Path,
    jsonl_path: pathlib.Path,
    limit_per_lang: int = 80,
) -> Dict:
    """Evaluates fertility, byte-fallback ratio, <unk> rate, and exact round-trip rate per language."""
    tok = load_vocab(vocab_path)
    by_lang: Dict[str, List[str]] = defaultdict(list)

    with jsonl_path.open("r", encoding="utf-8") as f:
        for line in f:
            raw = line.strip()
            if not raw:
                continue
            row = json.loads(raw)
            sl = row.get("source_lang")
            tl = row.get("target_lang")
            if sl and len(by_lang[sl]) < limit_per_lang:
                by_lang[sl].append(row.get("source_text", ""))
            if tl and len(by_lang[tl]) < limit_per_lang:
                by_lang[tl].append(row.get("target_text", ""))

    per_lang: Dict[str, Dict] = {}
    for lang, texts in sorted(by_lang.items()):
        total_words = 0
        total_pieces = 0
        unk_count = 0
        byte_fb = 0
        exact_rt = 0

        for txt in texts:
            words = txt.split()
            total_words += max(1, len(words))
            ids = tok.encode(txt)
            total_pieces += len(ids)
            for pid in ids:
                if pid == tok.unk_id:
                    unk_count += 1
                elif 0 <= pid < len(tok.pieces):
                    pstr = tok.pieces[pid].get("piece", "")
                    if pstr.startswith("<0x") and pstr.endswith(">"):
                        byte_fb += 1
            decoded = tok.decode(ids)
            if decoded.split() == txt.split():
                exact_rt += 1

        n_sent = max(1, len(texts))
        per_lang[lang] = {
            "sentences": len(texts),
            "fertility": round(total_pieces / max(1, total_words), 3),
            "unk_rate": round(unk_count / max(1, total_pieces), 5),
            "byte_fallback_rate": round(byte_fb / max(1, total_pieces), 5),
            "roundtrip_rate": round(exact_rt / n_sent, 4),
        }

    return {
        "vocab_path": str(vocab_path),
        "vocab_size": tok.vocab_size,
        "jsonl_path": str(jsonl_path),
        "languages_audited": len(per_lang),
        "per_language": per_lang,
    }
