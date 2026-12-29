"""Test exact trained inference display and raw receipt downloads."""
import hashlib
import json
import os
import sys
from urllib.request import urlopen
from playwright.sync_api import sync_playwright


def main(base):
    with urlopen(base + "data/index.json", timeout=30) as response:
        index = json.load(response)
    assert index["source_revision"] == os.environ["GITHUB_SHA"]
    with sync_playwright() as pw:
        browser = pw.chromium.launch()
        page = browser.new_page(viewport={"width":1280,"height":900}, accept_downloads=True)
        errors = []
        page.on("pageerror", lambda error: errors.append(str(error)))
        page.goto(base, wait_until="networkidle")
        page.locator("#view").wait_for()
        for record in index["records"]:
            r = record["result"]
            page.select_option("#example", record["id"])
            assert page.locator("#input").text_content() == record["message"]
            assert page.locator(".translation").first.text_content() == (r["translation"] or "(No translation; native engine abstained or rejected.)")
            assert r["status"] in page.locator(".route-meta").first.inner_text()
            if r.get("pivot_comparison"):
                assert page.locator(".translation").count() == 2
                p = r["pivot_comparison"]
                assert page.locator(".translation").nth(1).text_content() == (p["translation"] or "(No translation; native engine abstained or rejected.)")
            assert page.locator("#spans tr").count() == sum(len(s["placeholders"]) for s in r["segments"])
            with page.expect_download() as info:
                page.locator("#receipt").click()
            with open(info.value.path(), "rb") as file:
                assert hashlib.sha256(file.read()).hexdigest() == record["file_sha256"]
        page.set_viewport_size({"width":375,"height":800})
        assert page.evaluate("document.documentElement.scrollWidth <= window.innerWidth")
        assert not errors, errors
        browser.close()
    print("Actual trained native route outputs, protected spans, exact provenance receipts and mobile passed.")


if __name__ == "__main__":
    main(sys.argv[1])
