"""Fail-closed provenance and geometry checks for an external preview crop."""
from __future__ import annotations
import re
from pathlib import Path
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
CLEAN_ZERO_FIELDS = (
    "active_markdown_ranges",
    "code_copy_control_renders",
    "code_selection_renders",
    "diagram_control_renders",
    "hovered_markdown_spans",
    "hovered_preview_line_count",
    "image_control_renders",
    "image_hover_background_renders",
    "local_image_hover_background_renders",
)
INTERACTION_FIELDS = (
    "pointer_inside_content",
    "active_editor_line",
    *CLEAN_ZERO_FIELDS,
)
SEMVER = re.compile(
    r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"
    r"(?:-(?:0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*)"
    r"(?:\.(?:0|[1-9][0-9]*|[0-9]*[A-Za-z-][0-9A-Za-z-]*))*)?"
    r"(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?"
)
ENTRYPOINT = Path(__file__).with_name('verify-current-preview-crop.py')
