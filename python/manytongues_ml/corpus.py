"""OPUS rights-cleared parallel corpus ingestion, bounded streaming extraction,
and license-verified dataset preparation."""

from __future__ import annotations

import dataclasses
import hashlib
import json
import pathlib
import subprocess
import tempfile
import zipfile
from typing import Dict, List, Tuple

ROOT = pathlib.Path(__file__).resolve().parents[2]


@dataclasses.dataclass(frozen=True)
class OpusPairSpec:
    corpus_id: str
    corpus_name: str
    version: str
    license_name: str
    domain: str
    opus_pair: str
    opus_src: str
    opus_tgt: str
    mt_src: str
    mt_tgt: str
    max_rows: int


# Balanced multi-domain, multi-script launch pairs + reserved unseen pairs (be, ur, bn).
DEFAULT_OPUS_SPECS: List[OpusPairSpec] = [
    # Tatoeba (CC-BY 2.0 FR) — conversational
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "en-es", "en", "es", "eng_Latn", "spa_Latn", 5000),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "en-fr", "en", "fr", "eng_Latn", "fra_Latn", 5000),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "de-en", "de", "en", "deu_Latn", "eng_Latn", 5000),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "en-pt", "en", "pt", "eng_Latn", "por_Latn", 4500),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "en-ru", "en", "ru", "eng_Latn", "rus_Cyrl", 5000),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "en-uk", "en", "uk", "eng_Latn", "ukr_Cyrl", 4000),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "bg-en", "bg", "en", "bul_Cyrl", "eng_Latn", 3500),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "ar-en", "ar", "en", "arb_Arab", "eng_Latn", 4000),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "en-hi", "en", "hi", "eng_Latn", "hin_Deva", 3500),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "en-mr", "en", "mr", "eng_Latn", "mar_Deva", 3500),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "el-en", "el", "en", "ell_Grek", "eng_Latn", 3500),
    # Direct non-English OPUS pairs for direct vs pivot comparison
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "de-fr", "de", "fr", "deu_Latn", "fra_Latn", 4500),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "es-fr", "es", "fr", "spa_Latn", "fra_Latn", 4500),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "es-pt", "es", "pt", "spa_Latn", "por_Latn", 4500),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "de-es", "de", "es", "deu_Latn", "spa_Latn", 4000),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "fr-ru", "fr", "ru", "fra_Latn", "rus_Cyrl", 4000),
    # Wikimedia (CC-BY-SA 3.0) — encyclopedic & low-resource Persian / Swahili / Hindi / Arabic
    OpusPairSpec("opus_wikimedia_v20230407", "wikimedia", "v20230407", "CC-BY-SA 3.0", "encyclopedic", "en-fa", "en", "fa", "eng_Latn", "pes_Arab", 4000),
    OpusPairSpec("opus_wikimedia_v20230407", "wikimedia", "v20230407", "CC-BY-SA 3.0", "encyclopedic", "en-sw", "en", "sw", "eng_Latn", "swh_Latn", 3500),
    OpusPairSpec("opus_wikimedia_v20230407", "wikimedia", "v20230407", "CC-BY-SA 3.0", "encyclopedic", "en-hi", "en", "hi", "eng_Latn", "hin_Deva", 2500),
    OpusPairSpec("opus_wikimedia_v20230407", "wikimedia", "v20230407", "CC-BY-SA 3.0", "encyclopedic", "ar-fr", "ar", "fr", "arb_Arab", "fra_Latn", 3000),
    OpusPairSpec("opus_wikimedia_v20230407", "wikimedia", "v20230407", "CC-BY-SA 3.0", "encyclopedic", "de-ru", "de", "ru", "deu_Latn", "rus_Cyrl", 3000),
    OpusPairSpec("opus_wikimedia_v20230407", "wikimedia", "v20230407", "CC-BY-SA 3.0", "encyclopedic", "es-ru", "es", "ru", "spa_Latn", "rus_Cyrl", 3000),
    # Reserved unseen held-out trajectories (never enter train.jsonl!)
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "en-ur", "en", "ur", "eng_Latn", "urd_Arab", 450),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "be-en", "be", "en", "bel_Cyrl", "eng_Latn", 450),
    OpusPairSpec("opus_tatoeba_v2023_04_12", "Tatoeba", "v2023-04-12", "CC-BY 2.0 FR", "conversational", "bn-en", "bn", "en", "ben_Beng", "eng_Latn", 450),
]


def _download_zip(url: str, dest: pathlib.Path) -> bool:
    dest.parent.mkdir(parents=True, exist_ok=True)
    if dest.exists() and dest.stat().st_size > 1000:
        return True
    cmd = ["curl", "-fsSL", "--retry", "3", "--max-time", "90", "-o", str(dest), url]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        dest.unlink(missing_ok=True)
        return False
    return dest.exists() and dest.stat().st_size > 1000


def _extract_moses_from_zip(
    zip_path: pathlib.Path,
    spec: OpusPairSpec,
) -> List[Dict]:
    records: List[Dict] = []
    with zipfile.ZipFile(zip_path, "r") as zf:
        names = zf.namelist()
        src_cand = [n for n in names if n.endswith(f".{spec.opus_src}")]
        tgt_cand = [n for n in names if n.endswith(f".{spec.opus_tgt}")]
        if not src_cand or not tgt_cand:
            return records
        src_name = sorted(src_cand, key=len)[0]
        tgt_name = sorted(tgt_cand, key=len)[0]

        with zf.open(src_name) as fs, zf.open(tgt_name) as ft:
            count = 0
            for idx, (raw_s, raw_t) in enumerate(zip(fs, ft)):
                s = raw_s.decode("utf-8", errors="ignore").strip()
                t = raw_t.decode("utf-8", errors="ignore").strip()
                if len(s) < 4 or len(t) < 4 or len(s) > 320 or len(t) > 320:
                    continue
                ratio = max(len(s), len(t)) / max(1, min(len(s), len(t)))
                if ratio > 2.6:
                    continue
                if s.lower() == t.lower() and len(s) > 16:
                    continue

                # Emit forward and (for non-unseen hub pairs) symmetric reverse direction
                records.append(
                    {
                        "id": f"{spec.corpus_name}:{spec.opus_pair}:f:{idx}",
                        "corpus_id": spec.corpus_id,
                        "license": spec.license_name,
                        "domain": spec.domain,
                        "source_lang": spec.mt_src,
                        "target_lang": spec.mt_tgt,
                        "source_text": s,
                        "target_text": t,
                        "doc_id": None,
                        "segment_index": count,
                        "is_back_translated": False,
                    }
                )
                # Also create reverse direction for bidirectional multilingual training
                if spec.mt_src not in ("urd_Arab", "bel_Cyrl", "ben_Beng") and spec.mt_tgt not in (
                    "urd_Arab",
                    "bel_Cyrl",
                    "ben_Beng",
                ):
                    records.append(
                        {
                            "id": f"{spec.corpus_name}:{spec.opus_pair}:r:{idx}",
                            "corpus_id": spec.corpus_id,
                            "license": spec.license_name,
                            "domain": spec.domain,
                            "source_lang": spec.mt_tgt,
                            "target_lang": spec.mt_src,
                            "source_text": t,
                            "target_text": s,
                            "doc_id": None,
                            "segment_index": count,
                            "is_back_translated": False,
                        }
                    )
                count += 1
                if count >= spec.max_rows:
                    break
    return records


def _synthetic_product_and_code_switch_fixtures() -> List[Dict]:
    """Deterministic multi-domain technical & product-note fixtures with quantities and code-switch."""
    samples = [
        ("eng_Latn", "fra_Latn", "NovaCore v2.4 reduces inference latency by 34.5% across 12 shards.", "NovaCore v2.4 réduit la latence d'inférence de 34.5% sur 12 partitions.", "product_note"),
        ("deu_Latn", "fra_Latn", "NovaCore v2.4 senkt die Latenz um 34.5% auf 12 Shards.", "NovaCore v2.4 réduit la latence de 34.5% sur 12 partitions.", "product_note"),
        ("deu_Latn", "eng_Latn", "NovaCore v2.4 senkt die Latenz um 34.5% auf 12 Shards.", "NovaCore v2.4 reduces latency by 34.5% across 12 shards.", "product_note"),
        ("eng_Latn", "spa_Latn", "Deploy 8 worker replicas within a 45 ms latency budget.", "Despliega 8 réplicas de trabajo dentro de un presupuesto de latencia de 45 ms.", "technical"),
        ("spa_Latn", "fra_Latn", "El presupuesto de latencia se mantiene por debajo de 45 ms para 16 nodos.", "Le budget de latence reste inférieur à 45 ms pour 16 nœuds.", "technical"),
        ("eng_Latn", "rus_Cyrl", "Verify 256-bit SHA-256 hashes before loading 4 weight shards.", "Проверьте 256-битные хеши SHA-256 перед загрузкой 4 шардов весов.", "technical"),
        ("eng_Latn", "hin_Deva", "System throughput reached 1200 tokens per second at 15% memory.", "सिस्टम की क्षमता 15% मेमोरी पर 1200 टोकन प्रति सेकंड तक पहुंच गई।", "technical"),
        ("eng_Latn", "arb_Arab", "All 14 languages share 1 subword vocabulary with 99.8% coverage.", "تشترك جميع اللغات الـ 14 في مفردات فرعية واحدة بتغطية 99.8%.", "technical"),
        ("eng_Latn", "ell_Grek", "Export 320 aligned segments in TMX 1.4 and JSONL formats.", "Εξαγωγή 320 ευθυγραμμισμένων τμημάτων σε μορφές TMX 1.4 και JSONL.", "technical"),
        ("mar_Deva", "ukr_Cyrl", "नवीन आवृत्ती 2.0 मध्ये वेग 25% वाढला आहे.", "У новій версії 2.0 швидкість зросла на 25%.", "product_note"),
    ]
    rows = []
    for idx, (s_lang, t_lang, s_txt, t_txt, dom) in enumerate(samples):
        rows.append(
            {
                "id": f"fixture:{idx}",
                "corpus_id": "manytongues_synthetic_fixture",
                "license": "MIT (ManyTongues Synthetic Fixture)",
                "domain": dom,
                "source_lang": s_lang,
                "target_lang": t_lang,
                "source_text": s_txt,
                "target_text": t_txt,
                "doc_id": f"fixture_doc_{idx}",
                "segment_index": 0,
                "is_back_translated": False,
            }
        )
    return rows


def ingest_opus_corpora(
    out_dir: pathlib.Path,
    rust_bin: pathlib.Path,
    profile: str = "release",
    clean_cache: bool = True,
) -> Dict:
    """Downloads bounded OPUS datasets, writes deduplicated raw JSONL, and invokes Rust partitioning."""
    out_dir.mkdir(parents=True, exist_ok=True)
    raw_jsonl = out_dir / "raw_combined.jsonl"
    specs = DEFAULT_OPUS_SPECS if profile == "release" else [
        dataclasses.replace(s, max_rows=min(s.max_rows, 800)) for s in DEFAULT_OPUS_SPECS
    ]

    all_records: List[Dict] = []
    provenance_rows: List[Dict] = []

    with tempfile.TemporaryDirectory(prefix="manytongues_opus_") as tmp_dir:
        tmp_path = pathlib.Path(tmp_dir)
        for spec in specs:
            url = f"https://object.pouta.csc.fi/OPUS-{spec.corpus_name}/{spec.version}/moses/{spec.opus_pair}.txt.zip"
            zip_file = tmp_path / f"{spec.corpus_name}_{spec.opus_pair}.zip"
            ok = _download_zip(url, zip_file)
            extracted_count = 0
            zip_sha = ""
            if ok:
                zip_sha = hashlib.sha256(zip_file.read_bytes()).hexdigest()
                recs = _extract_moses_from_zip(zip_file, spec)
                extracted_count = len(recs)
                all_records.extend(recs)
                if clean_cache:
                    zip_file.unlink(missing_ok=True)
            provenance_rows.append(
                {
                    "corpus_id": spec.corpus_id,
                    "url": url,
                    "license": spec.license_name,
                    "domain": spec.domain,
                    "pair": f"{spec.mt_src}->{spec.mt_tgt}",
                    "downloaded": ok,
                    "zip_sha256": zip_sha,
                    "extracted_records": extracted_count,
                }
            )

    all_records.extend(_synthetic_product_and_code_switch_fixtures())

    tmp_jsonl = raw_jsonl.with_suffix(".jsonl.tmp")
    with tmp_jsonl.open("w", encoding="utf-8") as f:
        for rec in all_records:
            f.write(json.dumps(rec, ensure_ascii=False) + "\n")
    tmp_jsonl.replace(raw_jsonl)

    prov_path = out_dir / "corpus_provenance.json"
    prov_path.write_text(json.dumps(provenance_rows, indent=2), encoding="utf-8")

    # Invoke Rust corpus partitioner to enforce SimHash dedup, unseen reservation, and split freezing
    dev_n = 320 if profile == "release" else 60
    test_n = 320 if profile == "release" else 60
    cmd = [
        str(rust_bin),
        "corpus",
        "partition",
        "--input",
        str(raw_jsonl),
        "--out-dir",
        str(out_dir),
        "--seed",
        "42",
        "--dev-per-pair",
        str(dev_n),
        "--test-per-pair",
        str(test_n),
    ]
    proc = subprocess.run(cmd, check=True, capture_output=True, text=True)
    manifest = json.loads(proc.stdout)
    return manifest
