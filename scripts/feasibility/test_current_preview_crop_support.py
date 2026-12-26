"""Pure boundary tests for verify-current-preview-crop.py."""
from __future__ import annotations
import hashlib
import json
import struct
import tempfile
import unittest
import zlib
from pathlib import Path
from typing import Any
from types import SimpleNamespace
from verify_current_preview_crop_common import CLEAN_ZERO_FIELDS, INTERACTION_FIELDS
from verify_current_preview_crop_input_validation import VerificationError
from verify_current_preview_crop_cli import verify
VERIFIER_PATH = Path(__file__).with_name("verify-current-preview-crop.py")
verifier = SimpleNamespace(
    CLEAN_ZERO_FIELDS=CLEAN_ZERO_FIELDS,
    INTERACTION_FIELDS=INTERACTION_FIELDS,
    VerificationError=VerificationError,
    verify=verify,
)


def png_chunk(kind: bytes, data: bytes) -> bytes:
    return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)


def png_image(width: int, height: int) -> bytes:
    data = struct.pack(">IIBBBBB", width, height, 1, 0, 0, 0, 0)
    rows = (b"\x00" + bytes((width + 7) // 8)) * height
    return b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", data) + png_chunk(b"IDAT", zlib.compress(rows)) + png_chunk(b"IEND", b"")


def clean_state() -> dict[str, Any]:
    result: dict[str, Any] = {
        "pointer_inside_content": False,
        "active_editor_line": None,
        "active_markdown_ranges": 0,
        "code_copy_control_renders": 0,
        "code_selection_renders": 0,
        "diagram_control_renders": 0,
        "hovered_markdown_spans": 0,
        "hovered_preview_line_count": 0,
        "image_control_renders": 0,
        "image_hover_background_renders": 0,
        "local_image_hover_background_renders": 0,
        "completed_ui_frame_nr": 1223,
        "markdown_section_renders": 17,
        "pointer_position": {"x": 1.0, "y": 1.0},
    }
    return result


def geometry_document() -> dict[str, Any]:
    # 実producerのJSON構造を固定し、検証器の都合でfixtureを作り替えない。
    return {
        "schema_version": 1,
        "ui_pass_frame_nr": 1223,
        "configured_font_size": 14.0,
        "pixels_per_point": 2.0,
        "require_clean_interaction_state": True,
        "preview_geometry": {
            "scroll_y": 0.0,
            "viewport": {"x": 44.0, "y": 134.0, "width": 1187.0, "height": 2225.0},
            "physical_crop": {"x": 88, "y": 268, "width": 2374, "height": 4450},
            "content_top_y": 134.0,
            "full_screenshot": {"width": 2565, "height": 4774, "output_name": "sample-diagrams-full"},
        },
        "interaction_state": clean_state(),
    }


def manifest_document() -> dict[str, Any]:
    return {
        "schema_version": 1,
        "producer_repo": "https://github.com/HiroyukiFuruno/KatanA",
        "producer_commit": "a" * 40,
        "fixture": "katana/sample_diagrams.md",
        "dependency_versions": {"KDV": "0.5.8", "KUC": "0.4.1", "KRR": "0.7.2"},
        "sha256": {"crop": "0" * 64, "full": "0" * 64, "geometry": "0" * 64},
        "sizes": {"crop": {"width": 1280, "height": 2400}, "full": {"width": 2565, "height": 4774}},
        "expected_ui_frame_nr": 1223,
        "geometry_contract": {
            "config": 14,
            "font_scale": 2,
            "scroll_y": 0,
            "viewport": {"x": 44, "y": 134, "width": 1187, "height": 2225},
            "physical_crop": {"x": 88, "y": 268, "width": 2374, "height": 4450},
            "content_top_y": 134,
            "full_width": 2565,
            "full_height": 4774,
        },
    }


def write_native_fixture(directory: Path, lane: str, corruption: str, fixture: str = "katana/sample_diagrams.md") -> None:
    # native回帰も同じ公開factoryを使い、破損時は宣言hashを更新して実デコードを検証する。
    if list(directory.iterdir()) or lane not in ("crop", "full") or fixture not in ("katana/sample.md", "katana/sample_diagrams.md"):
        raise ValueError("native fixture requires an empty directory and a PNG lane")
    case = CurrentPreviewCropTestsBase()
    case.setUp()
    try:
        case.declaration["fixture"] = fixture
        case.write_manifest()
        case.verify_preserving_inputs()
        path = case.crop if lane == "crop" else case.full
        png = path.read_bytes()
        if corruption == "header-only":
            path.write_bytes(png[:33])
        elif corruption == "crc":
            length = struct.unpack(">I", png[33:37])[0]
            damaged = bytearray(png)
            damaged[41 + length] ^= 1
            path.write_bytes(damaged)
        elif corruption == "zlib":
            length = struct.unpack(">I", png[33:37])[0]
            payload = bytearray(png[41:41 + length])
            payload[0] = 0
            path.write_bytes(png[:33] + png_chunk(b"IDAT", payload) + png[45 + length:])
        elif corruption != "none":
            raise ValueError("unknown native PNG corruption")
        case.refresh_hashes()
        case.write_manifest()
        for source in (case.manifest, case.crop, case.full, case.geometry):
            with (directory / source.name).open("xb") as output:
                output.write(source.read_bytes())
    finally:
        case.tearDown()


class CurrentPreviewCropTestsBase(unittest.TestCase):
    def setUp(self) -> None:
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.crop = self.root / "crop.png"
        self.full = self.root / "full.png"
        self.geometry = self.root / "geometry.json"
        self.manifest = self.root / "manifest.json"
        self.crop.write_bytes(png_image(1280, 2400))
        self.full.write_bytes(png_image(2565, 4774))
        self.write_geometry(geometry_document())
        self.declaration = manifest_document()
        self.refresh_hashes()
        self.write_manifest()

    def tearDown(self) -> None:
        self.temp.cleanup()

    def write_geometry(self, value: dict[str, Any]) -> None:
        self.geometry.write_text(json.dumps(value), encoding="utf-8")

    def write_manifest(self) -> None:
        self.manifest.write_text(json.dumps(self.declaration), encoding="utf-8")

    def refresh_hashes(self) -> None:
        self.declaration["sha256"] = {
            "crop": hashlib.sha256(self.crop.read_bytes()).hexdigest(),
            "full": hashlib.sha256(self.full.read_bytes()).hexdigest(),
            "geometry": hashlib.sha256(self.geometry.read_bytes()).hexdigest(),
        }

    def reject(self, message: str) -> None:
        with self.assertRaisesRegex(verifier.VerificationError, message):
            self.verify_preserving_inputs()

    def verify_preserving_inputs(self) -> dict[str, Any]:
        before = {path: path.read_bytes() for path in (self.manifest, self.crop, self.full, self.geometry)}
        try:
            return verifier.verify(self.manifest, self.crop, self.full, self.geometry)
        finally:
            self.assertEqual({path: path.read_bytes() for path in before}, before)

    def set_geometry(self, doc: dict[str, Any]) -> None:
        self.write_geometry(doc)
        self.refresh_hashes()
        self.write_manifest()
