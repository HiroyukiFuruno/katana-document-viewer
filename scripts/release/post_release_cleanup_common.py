"""Audit or safely clean release branches only after a GitHub Release exists."""
from __future__ import annotations
from pathlib import Path
ENTRYPOINT = Path(__file__).with_name('post-release-cleanup.py')
