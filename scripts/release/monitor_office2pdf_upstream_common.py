"""Record whether KDV can safely evaluate a newer official office2pdf crate."""
from __future__ import annotations
import re
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
REGISTRY = "registry+https://github.com/rust-lang/crates.io-index"
CRATE_URL = "https://crates.io/api/v1/crates/office2pdf"
RELEASE_URL = "https://api.github.com/repos/developer0hye/office2pdf/releases/tags/v{version}"
VERSION = re.compile(r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$")
ENTRYPOINT = Path(__file__).with_name('monitor-office2pdf-upstream.py')
