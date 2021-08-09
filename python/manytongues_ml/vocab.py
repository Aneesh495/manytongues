"""Compatible Python reader/encoder/decoder for `.mtvoc` Unigram vocabularies."""

from __future__ import annotations

import hashlib
import json
import math
import pathlib
import struct
import unicodedata
from dataclasses import dataclass
from typing import Dict, List, Tuple

SPIECE_UNDERLINE = "\u2581"
VOCAB_SCHEMA_VERSION = "manytongues.vocab.v1"


@dataclass
class VocabData:
    schema_version: str
    vocab_size: int
    special_ids: Dict[str, int]
    pieces: List[Tuple[str, float, bool]]
    piece_to_id: Dict[str, int]
    max_piece_bytes: int
    sha256: str


def canonical_vocab_digest(schema_version: str, pieces: List[Tuple[str, float, bool]]) -> str:
    h = hashlib.sha256()
    h.update(schema_version.encode("utf-8"))
    h.update(struct.pack("<Q", len(pieces)))
    for piece, log_prob, is_ctrl in pieces:
        h.update(piece.encode("utf-8"))
        h.update(bytes([1 if is_ctrl else 0]))
        scaled = int(round(log_prob * 1_000_000.0))
        h.update(struct.pack("<q", scaled))
    return h.hexdigest()


def load_vocab(path: pathlib.Path) -> VocabData:
    raw = json.loads(path.read_text(encoding="utf-8"))
    if raw.get("schema_version") != VOCAB_SCHEMA_VERSION:
        raise ValueError(f"Unsupported vocab schema: {raw.get('schema_version')}")
    v = raw["vocab"]
    pieces: List[Tuple[str, float, bool]] = [
        (p["piece"], float(p["log_prob"]), bool(p["is_control"])) for p in v["pieces"]
    ]
    actual = canonical_vocab_digest(v["schema_version"], pieces)
    if actual != raw["payload_sha256"]:
        raise ValueError(f"Vocab checksum mismatch: expected {raw['payload_sha256']}, got {actual}")

    piece_to_id: Dict[str, int] = {}
    max_bytes = 1
    for idx, (piece, _, is_ctrl) in enumerate(pieces):
        piece_to_id[piece] = idx
        if not is_ctrl:
            max_bytes = max(max_bytes, len(piece.encode("utf-8")))

    return VocabData(
        schema_version=v["schema_version"],
        vocab_size=len(pieces),
        special_ids={k: int(val) for k, val in v["special_ids"].items()},
        pieces=pieces,
        piece_to_id=piece_to_id,
        max_piece_bytes=max_bytes,
        sha256=actual,
    )


def normalize_for_script_py(text: str, script: str) -> str:
    form = "NFKC" if script in ("Latn", "Cyrl") else "NFC"
    cleaned = text.replace("\ufeff", "").replace("\u00ad", "")
    if script == "Arab":
        cleaned = cleaned.replace("\u0640", "")
    norm = unicodedata.normalize(form, cleaned)
    return " ".join(norm.strip().split())


class UnigramTokenizer:
    """Exact Viterbi + byte-fallback tokenizer matching `manytongues-vocab`."""

    def __init__(self, data: VocabData) -> None:
        self.data = data
        self.pad_id = data.special_ids["pad_id"]
        self.bos_id = data.special_ids["bos_id"]
        self.eos_id = data.special_ids["eos_id"]
        self.unk_id = data.special_ids["unk_id"]

    def _encode_word(self, sp_word: str) -> List[int]:
        raw = sp_word.encode("utf-8")
        n = len(raw)
        if n == 0:
            return []
        best = [-math.inf] * (n + 1)
        back: List[Tuple[int, int] | None] = [None] * (n + 1)
        best[0] = 0.0

        # Identify UTF-8 char boundaries
        char_bounds = [0]
        pos = 0
        for ch in sp_word:
            pos += len(ch.encode("utf-8"))
            char_bounds.append(pos)
        bound_set = set(char_bounds)

        for start in char_bounds[:-1]:
            if best[start] == -math.inf:
                continue
            max_end = min(n, start + self.data.max_piece_bytes)
            matched = False
            for end in range(start + 1, max_end + 1):
                if end not in bound_set:
                    continue
                sub = raw[start:end].decode("utf-8")
                pid = self.data.piece_to_id.get(sub)
                if pid is not None and not self.data.pieces[pid][2]:
                    matched = True
                    cand = best[start] + self.data.pieces[pid][1]
                    if cand > best[end]:
                        best[end] = cand
                        back[end] = (start, pid)
            if not matched:
                # Advance one UTF-8 character via byte fallback
                next_pos = next(b for b in char_bounds if b > start)
                ch_len = next_pos - start
                first_tok = f"<0x{raw[start]:02X}>"
                pid = self.data.piece_to_id.get(first_tok, self.unk_id)
                cand = best[start] - 22.0 * ch_len
                if cand > best[next_pos]:
                    best[next_pos] = cand
                    back[next_pos] = (start, pid)

        segs: List[Tuple[int, int, int]] = []
        cur = n
        while cur > 0:
            step = back[cur]
            if step is None:
                break
            prev, pid = step
            segs.append((prev, cur, pid))
            cur = prev
        segs.reverse()

        out: List[int] = []
        for s, e, pid in segs:
            tok = self.data.pieces[pid][0]
            if tok.startswith("<0x") and tok.endswith(">") and (e - s) > 1:
                for b in raw[s:e]:
                    out.append(self.data.piece_to_id.get(f"<0x{b:02X}>", self.unk_id))
            else:
                out.append(pid)
        return out

    def encode_text(self, text: str, script: str) -> List[int]:
        norm = normalize_for_script_py(text, script)
        if not norm:
            return []
        ids: List[int] = []
        for word in norm.split(" "):
            if not word:
                continue
            ctrl = self.data.piece_to_id.get(word)
            if ctrl is not None and self.data.pieces[ctrl][2]:
                ids.append(ctrl)
                continue
            ids.extend(self._encode_word(SPIECE_UNDERLINE + word))
        return ids

    def encode_conditioned(
        self,
        text: str,
        src_lang: str,
        tgt_lang: str,
        style: str = "neutral",
        domain: str = "general",
    ) -> List[int]:
        src_script = src_lang.split("_")[-1]
        tgt_script = tgt_lang.split("_")[-1]
        ids: List[int] = []
        for tag in (
            f"<lang:{src_lang}>",
            f"<lang:{tgt_lang}>",
            f"<script:{tgt_script}>",
            f"<style:{style}>",
            f"<domain:{domain}>",
        ):
            tid = self.data.piece_to_id.get(tag)
            if tid is not None:
                ids.append(tid)
        ids.extend(self.encode_text(text, src_script))
        ids.append(self.eos_id)
        return ids

    def encode_target(self, text: str, tgt_lang: str) -> List[int]:
        tgt_script = tgt_lang.split("_")[-1]
        lang_tag = self.data.piece_to_id.get(f"<lang:{tgt_lang}>")
        prefix = [self.bos_id]
        if lang_tag is not None:
            prefix.append(lang_tag)
        return prefix + self.encode_text(text, tgt_script) + [self.eos_id]

    def decode(self, ids: List[int]) -> str:
        buf = bytearray()
        for tid in ids:
            if tid < 0 or tid >= self.data.vocab_size:
                continue
            piece, _, is_ctrl = self.data.pieces[tid]
            if piece.startswith("<0x") and piece.endswith(">") and len(piece) == 6:
                try:
                    buf.append(int(piece[3:5], 16))
                    continue
                except ValueError:
                    pass
            if is_ctrl:
                if piece.startswith("⟦"):
                    if buf and not buf.endswith(b" "):
                        buf.extend(b" ")
                    buf.extend(piece.encode("utf-8"))
                continue
            buf.extend(piece.encode("utf-8"))
        return buf.decode("utf-8", errors="replace").replace(SPIECE_UNDERLINE, " ").strip()
