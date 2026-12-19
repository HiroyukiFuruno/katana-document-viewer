"""PNG and PPM dimension parsing helpers."""
from __future__ import annotations

import struct
def png_dimension_error(
    data: bytes, *, min_width: int, min_height: int, label: str
) -> str | None:
    if len(data) < 24 or data[:8] != b"\x89PNG\r\n\x1a\n":
        return f"acceptance artifact is not a PNG: {label}."
    if data[12:16] != b"IHDR":
        return f"acceptance artifact PNG is missing IHDR chunk: {label}."
    width, height = struct.unpack(">II", data[16:24])
    if width < min_width or height < min_height:
        return (
            "acceptance artifact PNG is too small: "
            f"{label} is {width}x{height}, expected at least {min_width}x{min_height}."
        )
    return None


def ppm_dimension_error(
    data: bytes, *, expected_width: int, expected_height: int, label: str
) -> str | None:
    header = ppm_header(data)
    if header is None:
        return f"acceptance artifact is not a P6 PPM: {label}."
    magic, width, height, max_value, pixel_offset = header
    if magic != "P6":
        return f"acceptance artifact is not a P6 PPM: {label}."
    if width != expected_width or height != expected_height:
        return (
            "acceptance artifact PPM has wrong dimensions: "
            f"{label} is {width}x{height}, expected {expected_width}x{expected_height}."
        )
    if max_value != 255:
        return (
            "acceptance artifact PPM has unsupported max value: "
            f"{label} has {max_value}, expected 255."
        )
    expected_bytes = expected_width * expected_height * 3
    if len(data) - pixel_offset < expected_bytes:
        return (
            "acceptance artifact PPM pixel data is truncated: "
            f"{label} has {len(data) - pixel_offset} bytes, expected at least "
            f"{expected_bytes}."
        )
    return None


def ppm_header(data: bytes) -> tuple[str, int, int, int, int] | None:
    tokens: list[tuple[bytes, int]] = []
    index = 0
    while len(tokens) < 4 and index < len(data):
        while index < len(data) and data[index] in b" \t\r\n":
            index += 1
        if index < len(data) and data[index] == ord("#"):
            while index < len(data) and data[index] not in b"\r\n":
                index += 1
            continue
        start = index
        while index < len(data) and data[index] not in b" \t\r\n":
            index += 1
        if start == index:
            break
        tokens.append((data[start:index], index))
    if len(tokens) != 4:
        return None
    try:
        magic = tokens[0][0].decode("ascii")
        width = int(tokens[1][0])
        height = int(tokens[2][0])
        max_value = int(tokens[3][0])
    except (UnicodeDecodeError, ValueError):
        return None
    pixel_offset = tokens[3][1]
    if pixel_offset < len(data) and data[pixel_offset] in b" \t\r\n":
        pixel_offset += 1
    return (magic, width, height, max_value, pixel_offset)
