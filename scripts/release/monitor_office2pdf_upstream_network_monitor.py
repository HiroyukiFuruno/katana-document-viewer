from __future__ import annotations
import json
import urllib.request
from pathlib import Path
from typing import Any
from monitor_office2pdf_upstream_common import CRATE_URL, RELEASE_URL
from monitor_office2pdf_upstream_release_selection import decide
from monitor_office2pdf_upstream_release_selection import exact_office2pdf
from monitor_office2pdf_upstream_release_selection import latest_unyanked
from monitor_office2pdf_upstream_release_selection import lock_entry
from monitor_office2pdf_upstream_release_selection import unavailable


def fetch_json(url: str) -> dict[str, Any]:
    request = urllib.request.Request(url, headers={"Accept": "application/json", "User-Agent": "kdv-office2pdf-monitor"})
    with urllib.request.urlopen(request, timeout=30) as response:
        payload = json.load(response)
    if not isinstance(payload, dict):
        raise ValueError(f"unexpected JSON object from {url}")
    return payload


def monitor(root: Path) -> dict[str, Any]:
    current = exact_office2pdf((root / "Cargo.toml").read_text(encoding="utf-8"))
    locked = lock_entry((root / "Cargo.lock").read_text(encoding="utf-8"))
    if locked.get("version") != current:
        raise ValueError("Cargo.toml and Cargo.lock office2pdf versions disagree")
    try:
        crate = fetch_json(CRATE_URL)
        candidate = latest_unyanked(crate)
        release = fetch_json(RELEASE_URL.format(version=candidate))
    except (OSError, urllib.error.URLError, urllib.error.HTTPError, ValueError) as error:
        return unavailable(current, locked, error)
    return decide(current, locked, crate, release)
