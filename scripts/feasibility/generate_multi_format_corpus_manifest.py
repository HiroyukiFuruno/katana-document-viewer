from __future__ import annotations
import hashlib
import json
import zipfile
from pathlib import Path


def write_manifest(output: Path) -> None:
    entries = []
    for path in sorted(output.iterdir()):
        if not path.is_file() or path.name in {"README.md", "manifest.json"}:
            continue
        entry: dict[str, object] = {
            "name": path.name,
            "bytes": path.stat().st_size,
            "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
        }
        if path.suffix.lower() in {".docx", ".xlsx", ".pptx"}:
            with zipfile.ZipFile(path, "r") as archive:
                entry["zip_entries"] = len(archive.infolist())
                entry["zip_uncompressed_bytes"] = sum(
                    member.file_size for member in archive.infolist()
                )
        entries.append(entry)
    (output / "manifest.json").write_text(
        json.dumps({"fixtures": entries}, indent=2) + "\n",
        encoding="utf-8",
    )
