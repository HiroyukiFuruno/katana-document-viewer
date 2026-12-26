#!/usr/bin/env python3
"""Run Cargo in an owned output directory and reap completed builds."""
import os
from pathlib import Path
import sys

directory = str(Path(__file__).resolve().parent)
if directory not in sys.path:
    sys.path.insert(0, directory)

from scoped_cargo_cli import main, windows_child
from scoped_cargo_common import JOB_DRAIN_TIMEOUT_SECONDS, LEASE
from scoped_cargo_process_lifecycle import drain_posix_group, reap_posix
from scoped_cargo_resource_accounting import acquire_lease, allocated_bytes, remove_owned

# rust-verify と独立した再回収テストでも同じ所有権の判定を使う。
__all__ = [
    "JOB_DRAIN_TIMEOUT_SECONDS", "LEASE", "acquire_lease", "allocated_bytes",
    "drain_posix_group", "reap_posix", "remove_owned",
]

if __name__ == "__main__":
    if len(sys.argv) >= 3 and sys.argv[1] == "--internal-child" and os.name == "nt":
        sys.exit(windows_child(Path(sys.argv[2]), sys.argv[3:]))
    sys.exit(main())
