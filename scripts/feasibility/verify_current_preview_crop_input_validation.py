from __future__ import annotations
import hashlib
import json
import math
import struct
import zlib
from pathlib import Path
from typing import Any
from verify_current_preview_crop_common import PNG_SIGNATURE


class VerificationError(ValueError):
    """An input does not satisfy its immutable declaration."""


def require_object(value: Any, name: str) -> dict[str, Any]:
    if not isinstance(value, dict):
        raise VerificationError(f"{name} must be an object")
    return value


def require_int(value: Any, name: str, *, minimum: int | None = None) -> int:
    if isinstance(value, bool) or not isinstance(value, int):
        raise VerificationError(f"{name} must be an integer")
    if minimum is not None and value < minimum:
        raise VerificationError(f"{name} must be >= {minimum}")
    return value


def require_string(value: Any, name: str) -> str:
    if not isinstance(value, str):
        raise VerificationError(f"{name} must be a string")
    return value


def require_number(value: Any, name: str) -> int | float:
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        raise VerificationError(f"{name} must be a finite number")
    if isinstance(value, float) and not math.isfinite(value):
        raise VerificationError(f"{name} must be a finite number")
    return value


def unique_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        if key in result:
            raise VerificationError(f"duplicate JSON key: {key}")
        result[key] = value
    return result


def reject_constant(value: str) -> Any:
    raise VerificationError(f"invalid JSON numeric constant: {value}")


def finite_float(value: str) -> float:
    number = float(value)
    if not math.isfinite(number):
        raise VerificationError("non-finite JSON number")
    return number


def read_json(path: Path, name: str) -> dict[str, Any]:
    try:
        # 重複キーの上書きや非有限値を許すと、外部宣言の意味が変わってしまう。
        value = json.loads(
            path.read_text(encoding="utf-8"),
            object_pairs_hook=unique_object,
            parse_constant=reject_constant,
            parse_float=finite_float,
        )
    except (OSError, UnicodeError, ValueError) as error:
        raise VerificationError(f"cannot read {name}: {error}") from error
    return require_object(value, name)


def sha256_file(path: Path, name: str) -> str:
    digest = hashlib.sha256()
    try:
        with path.open("rb") as stream:
            for chunk in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(chunk)
    except OSError as error:
        raise VerificationError(f"cannot read {name}: {error}") from error
    return digest.hexdigest()


def png_dimensions(path: Path, name: str) -> tuple[int, int]:
    # ここでは先頭チャンクだけを検査し、画像全体のデコードはRust scorerに委ねる。
    try:
        with path.open("rb") as stream:
            header = stream.read(33)
    except OSError as error:
        raise VerificationError(f"cannot read {name}: {error}") from error
    if len(header) != 33 or header[:8] != PNG_SIGNATURE:
        raise VerificationError(f"{name} is not a PNG with an IHDR chunk")
    length, chunk_type = struct.unpack(">I4s", header[8:16])
    if length != 13 or chunk_type != b"IHDR":
        raise VerificationError(f"{name} has an invalid IHDR chunk")
    expected_crc = struct.unpack(">I", header[29:33])[0]
    actual_crc = zlib.crc32(header[12:29]) & 0xFFFFFFFF
    if actual_crc != expected_crc:
        raise VerificationError(f"{name} has an invalid IHDR CRC")
    width, height = struct.unpack(">II", header[16:24])
    if width == 0 or height == 0:
        raise VerificationError(f"{name} has invalid dimensions")
    return width, height
