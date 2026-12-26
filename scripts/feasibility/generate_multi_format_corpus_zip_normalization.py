from __future__ import annotations
import io
import zipfile
import xml.etree.ElementTree as ET
from pathlib import Path
from typing import Callable
from generate_multi_format_corpus_common import CORE_PROPERTY_NAMESPACES, ZIP_TIME


def normalize_core_properties(data: bytes) -> bytes:
    root = ET.fromstring(data)
    for name in ("created", "modified"):
        element = root.find(f"dcterms:{name}", CORE_PROPERTY_NAMESPACES)
        if element is not None:
            element.text = "2026-01-01T00:00:00Z"
    return ET.tostring(root, encoding="utf-8", xml_declaration=False)


def normalize_zip_bytes(source_bytes: bytes) -> bytes:
    with zipfile.ZipFile(io.BytesIO(source_bytes), "r") as source:
        members = [(info.filename, source.read(info.filename)) for info in source.infolist()]

    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as target:
        for name, data in sorted(members):
            if name == "docProps/core.xml":
                data = normalize_core_properties(data)
            elif Path(name).suffix.lower() in {".docx", ".xlsx", ".pptx"}:
                data = normalize_zip_bytes(data)
            info = zipfile.ZipInfo(name, ZIP_TIME)
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o600 << 16
            target.writestr(info, data)
    return buffer.getvalue()


def normalize_zip(path: Path) -> None:
    path.write_bytes(normalize_zip_bytes(path.read_bytes()))


def rewrite_zip(path: Path, transform: Callable[[dict[str, bytes]], None]) -> None:
    with zipfile.ZipFile(path, "r") as source:
        members = {info.filename: source.read(info.filename) for info in source.infolist()}
    transform(members)

    buffer = io.BytesIO()
    with zipfile.ZipFile(buffer, "w", zipfile.ZIP_DEFLATED) as target:
        for name, data in sorted(members.items()):
            target.writestr(name, data)
    path.write_bytes(normalize_zip_bytes(buffer.getvalue()))
