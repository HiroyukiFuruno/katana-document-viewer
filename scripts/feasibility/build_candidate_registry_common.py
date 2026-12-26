"""Build a loopback sparse Cargo registry from one packaged crate.

This preflight diagnostic writes registry files only; it never starts a
server, publishes a crate, or changes Cargo's crates.io resolution.
"""
from __future__ import annotations
import re
from pathlib import Path
SCRIPT_DIR = Path(__file__).resolve().parent
PACKAGE_NAME_RE = re.compile(r"^[A-Za-z0-9][A-Za-z0-9_-]*$")
VERSION_RE = re.compile(r"^\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$")
VERSION_REQUIREMENT_PART_RE = re.compile(
    r"\s*(?:\*|(?:\^|~|>=|<=|>|<|=)?\s*(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*|\*))?(?:\.(?:0|[1-9][0-9]*|\*))?(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?)\s*"
)
LOOPBACK_URL_RE = re.compile(r"^http://127\.0\.0\.1:(\d+)$")
CRATES_IO_INDEX_URL = "https://github.com/rust-lang/crates.io-index"
MAX_CRATE_BYTES = 128 * 1024 * 1024
MAX_ARCHIVE_MEMBERS = 50_000
MAX_ARCHIVE_UNPACKED_BYTES = 512 * 1024 * 1024
MAX_MANIFEST_BYTES = 1024 * 1024
ENTRYPOINT = Path(__file__).with_name('build_candidate_registry.py')
