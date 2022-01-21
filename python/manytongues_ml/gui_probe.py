"""End-to-end live Axum HTTP/SSE & Web UI verification probe for Gate G06.
Exercises real health, capabilities, matrix, code-switched translation (direct vs pivot),
glossary validation, revision persistence, multi-format exports, and SPA assets."""

from __future__ import annotations

import json
import pathlib
import urllib.error
import urllib.request
from typing import Dict


def _http_json(url: str, method: str = "GET", payload: Dict | None = None) -> Dict:
    data = json.dumps(payload).encode("utf-8") if payload is not None else None
    headers = {"Content-Type": "application/json"} if data is not None else {}
    req = urllib.request.Request(url, data=data, headers=headers, method=method)
    with urllib.request.urlopen(req, timeout=20) as resp:
        return json.loads(resp.read().decode("utf-8"))


def _http_text(url: str) -> str:
    req = urllib.request.Request(url, method="GET")
    with urllib.request.urlopen(req, timeout=15) as resp:
        return resp.read().decode("utf-8")


def run_gui_and_api_probe(base_url: str, out_json: pathlib.Path | None = None) -> Dict:
    """Probes live HTTP API & SPA endpoints and validates all Gate G06 contracts."""
    base = base_url.rstrip("/")
    results: Dict[str, Dict] = {}

    health = _http_json(f"{base}/api/v1/health")
    assert health.get("status") == "ok" and health.get("offline_only") is True
    results["health"] = health

    caps = _http_json(f"{base}/api/v1/capabilities")
    assert len(caps.get("languages", [])) >= 14
    results["capabilities_count"] = {"languages": len(caps["languages"])}

    # Check SPA index shell serves cleanly
    index_html = _http_text(f"{base}/")
    assert "<div id=\"root\">" in index_html or "ManyTongues" in index_html
    results["spa_shell"] = {"bytes": len(index_html), "ok": True}

    # Mandatory code-switched product note (eng -> fra with glossary & preserved quantities)
    tr_req = {
        "text": (
            "NovaCore v2.4 reduces inference latency by 34.5% across 12 shards; "
            "note that latency budget remains strict (परिवर्तनशील नहीं). "
            "Contact ops@novacore.io for €490 enterprise tiers."
        ),
        "source_lang": "eng_Latn",
        "target_lang": "fra_Latn",
        "style": "technical",
        "domain": "product_note",
        "route_mode": "compare_direct_and_pivot",
        "glossary": [
            {
                "id": "probe_g1",
                "source_term": "latency budget",
                "target_term": "budget de latence",
                "source_lang": "eng_Latn",
                "target_lang": "fra_Latn",
                "case_sensitive": False,
                "protected_brand": False,
            },
            {
                "id": "probe_g2",
                "source_term": "shards",
                "target_term": "partitions",
                "source_lang": "eng_Latn",
                "target_lang": "fra_Latn",
                "case_sensitive": False,
                "protected_brand": False,
            },
        ],
        "protected_brands": ["NovaCore"],
        "carryover_context": [],
    }
    tr = _http_json(f"{base}/api/v1/translate", method="POST", payload=tr_req)
    assert tr["metrics"]["placeholders_preserved"] == tr["metrics"]["placeholders_expected"]
    assert "NovaCore" in tr["translation"]
    assert "34.5%" in tr["translation"]
    assert tr.get("pivot_comparison") is not None
    results["code_switched_translate"] = {
        "request_id": tr["request_id"],
        "status": tr["status"],
        "confidence": tr["confidence"],
        "placeholders": f"{tr['metrics']['placeholders_preserved']}/{tr['metrics']['placeholders_expected']}",
        "has_pivot_comparison": True,
    }

    # Revision edit persistence & provenance diff check
    rev = _http_json(
        f"{base}/api/v1/revise",
        method="POST",
        payload={
            "request_id": tr["request_id"],
            "segment_index": 0,
            "editor": "g06_probe",
            "updated_text": tr["segments"][0]["target_text"] + " [verified]",
            "reason": "G06 live probe edit",
        },
    )
    assert len(rev["provenance"]["revisions"]) >= 1
    results["revision"] = {"revisions_count": len(rev["provenance"]["revisions"])}

    # Check export formats (JSONL, TMX, TSV, Markdown)
    export_sizes: Dict[str, int] = {}
    for fmt in ("jsonl", "tmx", "tsv", "markdown"):
        body = _http_text(f"{base}/api/v1/export/{tr['request_id']}?format={fmt}")
        assert len(body) > 20
        export_sizes[fmt] = len(body)
    results["exports"] = export_sizes

    # Check new endpoints (/api/v1/sessions, /api/v1/glossary/validate, /metrics)
    sessions = _http_json(f"{base}/api/v1/sessions?limit=5")
    assert sessions["count"] >= 1
    gval = _http_json(
        f"{base}/api/v1/glossary/validate",
        method="POST",
        payload={"rules": tr_req["glossary"]},
    )
    assert gval["valid"] is True
    prom = _http_text(f"{base}/metrics")
    assert "manytongues_requests_total" in prom
    results["telemetry_and_sessions"] = {
        "sessions": sessions["count"],
        "glossary_valid": gval["valid"],
        "metrics_bytes": len(prom),
    }

    # Unseen / unsupported safety check
    unseen = _http_json(
        f"{base}/api/v1/translate",
        method="POST",
        payload={
            "text": "Latency dropped 20%.",
            "source_lang": "eng_Latn",
            "target_lang": "urd_Arab",
            "route_mode": "auto",
            "glossary": [],
            "protected_brands": [],
            "carryover_context": [],
        },
    )
    assert unseen["confidence"] <= 0.45
    results["unseen_safety_gate"] = {
        "status": unseen["status"],
        "confidence": unseen["confidence"],
        "capped": unseen["confidence"] <= 0.45,
    }

    summary = {"passed": True, "base_url": base, "checks": results}
    if out_json is not None:
        out_json.parent.mkdir(parents=True, exist_ok=True)
        out_json.write_text(json.dumps(summary, indent=2), encoding="utf-8")
    return summary
