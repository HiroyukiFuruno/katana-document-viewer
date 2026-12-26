from __future__ import annotations

import json
import shutil
import tempfile
from pathlib import Path
from typing import Any


def write_registry(
    output: Path,
    package_name: str,
    package_version: str,
    config: dict[str, str],
    metadata: dict[str, Any],
    crate: Path,
    digest: str,
) -> dict[str, Any]:
    temporary = Path(tempfile.mkdtemp(prefix=".candidate-registry-", dir=output.parent))
    try:
        index_dir = temporary / "index"
        index_file = index_dir / index_path(package_name)
        index_file.parent.mkdir(parents=True, exist_ok=True)
        (index_dir / "config.json").write_text(json.dumps(config, sort_keys=True) + "\n", encoding="utf-8")
        index_file.write_text(json.dumps(metadata, sort_keys=True, separators=(",", ":")) + "\n", encoding="utf-8")
        download = temporary / "crates" / package_name / package_version / "download"
        download.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(crate, download)
        evidence = {
            "package": {"name": package_name, "version": package_version, "sha256": digest},
            "paths": {"index": str(index_file.relative_to(temporary)), "download": str(download.relative_to(temporary))},
            "urls": config,
        }
        evidence_path = temporary / "candidate-registry-evidence.json"
        evidence_path.write_text(json.dumps(evidence, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        temporary.rename(output)
        return evidence
    finally:
        if temporary.exists():
            shutil.rmtree(temporary)


def index_path(name: str) -> Path:
    if len(name) == 1:
        return Path("1") / name
    if len(name) == 2:
        return Path("2") / name
    if len(name) == 3:
        return Path("3") / name[0] / name
    return Path(name[:2]) / name[2:4] / name
