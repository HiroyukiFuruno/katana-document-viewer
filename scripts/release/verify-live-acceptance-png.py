#!/usr/bin/env python3
"""Verify dimensions and theme-switch evidence in live acceptance PNGs."""

import pathlib
import struct
import sys
import zlib


def load_png(path: pathlib.Path) -> tuple[int, int, int, list[bytes]]:
    data = path.read_bytes()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"{path} is not a PNG")
    pos = 8
    width = height = color_type = None
    idat: list[bytes] = []
    while pos < len(data):
        size = struct.unpack(">I", data[pos : pos + 4])[0]
        kind = data[pos + 4 : pos + 8]
        payload = data[pos + 8 : pos + 8 + size]
        pos += 12 + size
        if kind == b"IHDR":
            width, height, bit_depth, color_type, _, _, interlace = struct.unpack(">IIBBBBB", payload)
            if bit_depth != 8 or color_type not in (2, 6) or interlace != 0:
                raise ValueError(f"{path} uses unsupported PNG format")
        elif kind == b"IDAT":
            idat.append(payload)
        elif kind == b"IEND":
            break
    if width is None or height is None or color_type is None:
        raise ValueError(f"{path} is missing IHDR")
    bytes_per_pixel = 4 if color_type == 6 else 3
    stride = width * bytes_per_pixel
    raw = zlib.decompress(b"".join(idat))
    rows: list[bytes] = []
    previous = bytearray(stride)
    index = 0
    for _ in range(height):
        filter_type = raw[index]
        index += 1
        current = bytearray(raw[index : index + stride])
        index += stride
        for i in range(stride):
            left = current[i - bytes_per_pixel] if i >= bytes_per_pixel else 0
            up = previous[i]
            upper_left = previous[i - bytes_per_pixel] if i >= bytes_per_pixel else 0
            if filter_type == 1:
                current[i] = (current[i] + left) & 0xFF
            elif filter_type == 2:
                current[i] = (current[i] + up) & 0xFF
            elif filter_type == 3:
                current[i] = (current[i] + ((left + up) // 2)) & 0xFF
            elif filter_type == 4:
                estimate = left + up - upper_left
                distances = (abs(estimate - left), abs(estimate - up), abs(estimate - upper_left))
                predictor = (left, up, upper_left)[distances.index(min(distances))]
                current[i] = (current[i] + predictor) & 0xFF
            elif filter_type != 0:
                raise ValueError(f"{path} uses unsupported PNG filter {filter_type}")
        rows.append(bytes(current))
        previous = current
    return width, height, bytes_per_pixel, rows


def luminance(red: int, green: int, blue: int) -> int:
    return (299 * red + 587 * green + 114 * blue) // 1000


def brightness_counts(rows: list[bytes], bytes_per_pixel: int) -> tuple[int, int]:
    bright = dark = 0
    for row in rows:
        for index in range(0, len(row), bytes_per_pixel):
            value = luminance(row[index], row[index + 1], row[index + 2])
            bright += value > 230
            dark += value < 40
    return bright, dark


def content_metrics(rows: list[bytes], bytes_per_pixel: int, unique_threshold: int) -> tuple[int, int]:
    bright = 0
    unique: set[tuple[int, int, int]] = set()
    for row in rows:
        for index in range(0, len(row), bytes_per_pixel):
            red, green, blue = row[index : index + 3]
            bright += luminance(red, green, blue) > 140
            if len(unique) <= unique_threshold:
                unique.add((red, green, blue))
    return bright, len(unique)


def compare(before: pathlib.Path, after: pathlib.Path) -> tuple[int, int, int, int, int, int, int]:
    width, height, bytes_per_pixel, before_rows = load_png(before)
    after_width, after_height, after_bpp, after_rows = load_png(after)
    expected_width, expected_height = map(int, sys.argv[3:5])
    if (width, height) != (expected_width, expected_height):
        raise ValueError(f"{before} has unexpected size {width}x{height}, expected {expected_width}x{expected_height}")
    if (after_width, after_height) != (expected_width, expected_height):
        raise ValueError(f"{after} has unexpected size {after_width}x{after_height}, expected {expected_width}x{expected_height}")
    if bytes_per_pixel != after_bpp:
        raise ValueError("live acceptance screenshots have different PNG formats")
    changed = 0
    for before_row, after_row in zip(before_rows, after_rows):
        for index in range(0, len(before_row), bytes_per_pixel):
            delta = sum(abs(before_row[index + offset] - after_row[index + offset]) for offset in range(3))
            changed += delta > 30
    before_bright, before_dark = brightness_counts(before_rows, bytes_per_pixel)
    after_bright, after_dark = brightness_counts(after_rows, bytes_per_pixel)
    content_bright, unique_colors = content_metrics(before_rows, bytes_per_pixel, int(sys.argv[9]))
    return changed, before_bright, after_bright, before_dark, after_dark, content_bright, unique_colors


live_path, light_path = map(pathlib.Path, sys.argv[1:3])
changed_pixels, before_bright, after_bright, before_dark, after_dark, content_bright, unique_colors = compare(live_path, light_path)
bright_delta = after_bright - before_bright
dark_delta = before_dark - after_dark
min_changed, min_bright_delta, min_dark_delta = map(int, sys.argv[5:8])
min_bright_content, min_unique_colors = map(int, sys.argv[8:10])
if content_bright < min_bright_content or unique_colors < min_unique_colors:
    raise SystemExit(
        "live acceptance headless interactive screenshot did not render content: "
        f"bright_content_pixels={content_bright} unique_colors={unique_colors}"
    )
print(f"storybook live acceptance interactive content ready source=headless bright_content_pixels={content_bright} unique_colors={unique_colors}")
if changed_pixels < min_changed or bright_delta < min_bright_delta or dark_delta < min_dark_delta:
    raise SystemExit(
        "live acceptance light screenshot did not switch to light theme: "
        f"changed_pixels={changed_pixels} bright_delta={bright_delta} dark_delta={dark_delta}"
    )
print(f"storybook live acceptance theme switch verified: changed_pixels={changed_pixels} bright_delta={bright_delta} dark_delta={dark_delta}")
