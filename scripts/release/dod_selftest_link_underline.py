"""Regression cases for link underline geometry."""
from __future__ import annotations

try:
    from scripts.release.dod_geometry_bands import link_band_from_mask
    from scripts.release.dod_link_underline_metrics import acceptance_artifact_link_underline_errors_from_values
except ModuleNotFoundError:
    from dod_geometry_bands import link_band_from_mask
    from dod_link_underline_metrics import acceptance_artifact_link_underline_errors_from_values

def link_underline_selftest_failures() -> list[str]:
    failures: list[str] = []
    def test_mask(rectangles: tuple[tuple[int, int, int, int], ...]) -> bytes:
        mask = bytearray(120 * 40)
        for min_x, min_y, max_x, max_y in rectangles:
            for y in range(min_y, max_y + 1):
                for x in range(min_x, max_x + 1):
                    mask[y * 120 + x] = 255
        return bytes(mask)

    separated = test_mask(((20, 10, 24, 14), (20, 20, 50, 20)))
    touching = test_mask(((20, 10, 24, 14), (20, 14, 50, 14)))
    two_links = test_mask(
        ((20, 10, 24, 14), (20, 20, 40, 20), (80, 10, 84, 14), (80, 20, 119, 20))
    )
    stripe = test_mask(((20, 10, 50, 14),))
    if link_band_from_mask(120, 40, stripe, (20, 50)) is not None:
        failures.append("link underline self-test accepted a thick stripe without text")
    for name, mask, expected_x, actual_x in (
        ("separated", separated, (20, 50), (20, 50)),
        ("touching", touching, (20, 50), (20, 50)),
        ("neighbor-priority", two_links, (20, 50), (20, 40)),
    ):
        band = link_band_from_mask(120, 40, mask, expected_x)
        if band is None or band.min_x != actual_x[0] or band.max_x != actual_x[1]:
            failures.append(f"link underline self-test failed {name} detection")
    if link_band_from_mask(120, 40, test_mask(((20, 10, 24, 14),))) is not None:
        failures.append("link underline self-test accepted a glyph without underline")
    if link_band_from_mask(120, 40, test_mask(((20, 20, 50, 20),))) is not None:
        failures.append("link underline self-test accepted a line without glyph")
    thresholds = {"link": (20, 50, 0, 30, 20, 40, 20, 500, 20)}
    valid = (20, 50, 10, 20, 268, 31)
    if not acceptance_artifact_link_underline_errors_from_values(
        {"link": (valid[0] - 40, valid[1] - 40, *valid[2:])}, thresholds
    ):
        failures.append("link underline self-test accepted a horizontally moved link")
    if not acceptance_artifact_link_underline_errors_from_values(
        {"link": (valid[0], valid[1], valid[2] + 40, valid[3] + 40, *valid[4:])}, thresholds
    ):
        failures.append("link underline self-test accepted a vertically moved link")
    return failures
