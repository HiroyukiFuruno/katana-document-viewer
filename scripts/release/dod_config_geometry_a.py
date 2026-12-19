"""Storybook acceptance DoD configuration."""
from __future__ import annotations
try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_config_paths import *
    from scripts.release.dod_config_metrics import *
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_config_paths import *
    from dod_config_metrics import *
REQUIRED_ACCEPTANCE_CROP_CHANGED_PIXELS = (
    (
        ROOT / "target/acceptance/text-regression-crops/title-body.png",
        ROOT / "target/acceptance/text-regression-crops/hover-highlight.png",
        250,
    ),
)
REQUIRED_ACCEPTANCE_HOVER_HIGHLIGHT_BANDS = (
    (
        ROOT / "target/kdv-storybook-window-hover-smoke.png",
        ROOT / "target/kdv-storybook-window-hover-smoke-hover.png",
        515,
        1264,
        80,
        113,
        747,
        749,
        31,
        33,
        23_400,
        24_400,
    ),
)
REQUIRED_ACCEPTANCE_TITLE_BODY_TEXT_BANDS = (
    (
        ROOT / "target/acceptance/text-regression-crops/title-body.png",
        "title heading",
        12,
        22,
        38,
        48,
        380,
        480,
        22,
        30,
        2_100,
        2_800,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/title-body.png",
        "body first line",
        11,
        21,
        89,
        97,
        620,
        750,
        14,
        20,
        1_750,
        2_700,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/title-body.png",
        "body second line",
        12,
        22,
        110,
        118,
        450,
        540,
        14,
        20,
        1_550,
        2_100,
    ),
)
REQUIRED_ACCEPTANCE_SIDEBAR_SELECTED_ROW_BANDS = (
    (
        ROOT / "target/kdv-storybook-window-sidebar-smoke.png",
        38,
        42,
        90,
        112,
        440,
        460,
        20,
        24,
        8_500,
        10_000,
    ),
    (
        ROOT / "target/kdv-storybook-window-sidebar-narrow-smoke.png",
        38,
        42,
        90,
        112,
        440,
        460,
        20,
        24,
        8_500,
        10_000,
    ),
    (
        ROOT / "target/kdv-storybook-window-sidebar-large-smoke.png",
        38,
        42,
        90,
        112,
        440,
        460,
        20,
        24,
        8_500,
        10_000,
    ),
)
# WHY: 独立 KatanA 参照の表高と位置に合わせ、行数・文字間隔の検査は維持する。
REQUIRED_ACCEPTANCE_TABLE_SECTION_BANDS = (
    ("5. Tables heading", 0, 40),
    ("5.1 Basic Table heading", 50, 90),
    ("basic table header row", 105, 145),
    ("basic table bottom row", 250, 275),
    ("5.2 Table with Alignment heading", 310, 345),
    ("alignment table first row", 365, 395),
    ("alignment table bottom row", 435, 465),
    ("5.3 Single Row Table heading", 495, 530),
)
