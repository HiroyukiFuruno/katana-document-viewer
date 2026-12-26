from __future__ import annotations
from typing import Any
from verify_current_preview_crop_common import CLEAN_ZERO_FIELDS
from verify_current_preview_crop_input_validation import VerificationError
from verify_current_preview_crop_input_validation import require_int
from verify_current_preview_crop_input_validation import require_object


def validate_interactions(value: Any, name: str) -> None:
    state = require_object(value, name)
    if state.get("pointer_inside_content") is not False:
        raise VerificationError(f"{name}.pointer_inside_content must be false")
    if "active_editor_line" not in state or state["active_editor_line"] is not None:
        raise VerificationError(f"{name}.active_editor_line must exist and be null")
    for field in CLEAN_ZERO_FIELDS:
        require_int(state.get(field), f"{name}.{field}")
        if state[field] != 0:
            raise VerificationError(f"{name}.{field} must be 0")
