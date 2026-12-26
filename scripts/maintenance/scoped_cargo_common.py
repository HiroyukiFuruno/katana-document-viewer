"""Run a single Cargo build/check/test with an owned, disposable output directory."""
from pathlib import Path

PREFIX = "kdv-cargo-"
MARKER = ".kdv-scoped-cargo.json"
LEASE = ".lease"
LIMIT_BYTES = 40 * 1024 * 1024 * 1024
JOB_DRAIN_TIMEOUT_SECONDS = 30
JOB_TERMINATION_TIMEOUT_SECONDS = 5
ENTRYPOINT = Path(__file__).with_name('scoped-cargo.py')
