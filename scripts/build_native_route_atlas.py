"""Run the trained native release model on owned, synthetic inputs only."""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile

ARCHIVE_SHA = "3b403dad00535f1badaa38446f37629eae4cd51ec1e8b4abdf75e6428bcc0f39"
OUT = Path("web/native-atlas/data")
CASES = [
    ("en-fr", "eng_Latn", "fra_Latn", "direct", "LumaLab uses 12 sensors. The sample is 34.5% brighter."),
    ("en-es", "eng_Latn", "spa_Latn", "direct", "The garden has 24 blue flowers and 3 small trees."),
    ("de-fr", "deu_Latn", "fra_Latn", "compare", "Das Modell hat 12 Schichten und verarbeitet 34.5% mehr Daten."),
]


def digest(data):
    return hashlib.sha256(data).hexdigest()


def main():
    archive = Path(os.environ["MT_RELEASE_ARCHIVE"])
    assert digest(archive.read_bytes()) == ARCHIVE_SHA
    OUT.mkdir(parents=True, exist_ok=True)
    records = []
    with tempfile.TemporaryDirectory() as tmp:
        temp = Path(tmp)
        with tarfile.open(archive) as tar:
            for name in ("manytongues_seed17.mtw", "manytongues.mtvoc"):
                matches = [m for m in tar.getmembers() if Path(m.name).name == name and m.isfile()]
                assert len(matches) == 1 and 0 < matches[0].size < 32 * 1024 * 1024, name
                with tar.extractfile(matches[0]) as source:
                    (temp / name).write_bytes(source.read())
        model, vocab = temp / "manytongues_seed17.mtw", temp / "manytongues.mtvoc"
        model_file_sha = digest(model.read_bytes())
        vocab_file_sha = digest(vocab.read_bytes())
        header_length = int.from_bytes(model.read_bytes()[4:12], "little")
        header = json.loads(model.read_bytes()[12:12+header_length])
        assert header["model_id"] == "manytongues-multi-seed17", header["model_id"]
        for key, source, target, route, message in CASES:
            args = ["target/release/manytongues", "translate", "--text", message, "--source", source, "--target", target,
                    "--route", route, "--model", str(model), "--vocab", str(vocab), "--json", "--brands", "LumaLab"]
            raw = subprocess.check_output(args, timeout=150)
            result = json.loads(raw)
            prov = result["provenance"]
            assert prov["model_id"] == header["model_id"] and prov["model_sha256"] == header["payload_sha256"]
            assert result["target_lang"] == target
            assert prov["source_sha256"] == digest(message.encode("utf-8"))
            assert result["metrics"]["placeholders_preserved"] <= result["metrics"]["placeholders_expected"]
            (OUT / (key + ".json")).write_bytes(raw)
            records.append({"id": key, "source": source, "target": target, "mode": route, "message": message,
                            "file_sha256": digest(raw), "result": result})
    index = {"source_revision": os.environ["GITHUB_SHA"], "model_release": "v0.1.0", "archive_sha256": ARCHIVE_SHA,
             "model_file_sha256": model_file_sha, "vocab_file_sha256": vocab_file_sha,
             "records": records}
    (OUT / "index.json").write_text(json.dumps(index, ensure_ascii=False, indent=2) + "\n")
    print("Three trained native model calls and exact model/source provenance verified; no corpus or model copied to site.")


if __name__ == "__main__":
    main()
