"""Storybook acceptance DoD configuration."""
from __future__ import annotations

import sys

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
MACOS_HOVER_HIGHLIGHT_BANDS = (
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
MACOS_TITLE_BODY_TEXT_BANDS = (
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
# 各 OS の独立 KatanA 参照を使用する。候補画像の計測値で参照を選択しない。
LINUX_RENDERING = sys.platform == "linux"
LINUX_HOVER_HIGHLIGHT_BANDS = (
    (*MACOS_HOVER_HIGHLIGHT_BANDS[0][:2], 515, 1264, 78, 111, 747, 749, 30, 32, 22_700, 23_700),
)
LINUX_TITLE_BODY_TEXT_BANDS = (
    (*MACOS_TITLE_BODY_TEXT_BANDS[0][:2], 12, 22, 35, 45, 310, 410, 21, 27, 1_600, 2_300),
    (*MACOS_TITLE_BODY_TEXT_BANDS[1][:2], 11, 21, 85, 93, 620, 750, 14, 20, 1_900, 2_750),
    (*MACOS_TITLE_BODY_TEXT_BANDS[2][:2], 12, 22, 105, 113, 350, 440, 14, 20, 1_100, 1_650),
)
REQUIRED_ACCEPTANCE_HOVER_HIGHLIGHT_BANDS = (
    LINUX_HOVER_HIGHLIGHT_BANDS if LINUX_RENDERING else MACOS_HOVER_HIGHLIGHT_BANDS
)
REQUIRED_ACCEPTANCE_TITLE_BODY_TEXT_BANDS = (
    LINUX_TITLE_BODY_TEXT_BANDS if LINUX_RENDERING else MACOS_TITLE_BODY_TEXT_BANDS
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
    ("basic table bottom row", *((245, 270) if LINUX_RENDERING else (250, 275))),
    ("5.2 Table with Alignment heading", 310, 345),
    ("alignment table first row", *((357, 387) if LINUX_RENDERING else (365, 395))),
    ("alignment table bottom row", *((427, 457) if LINUX_RENDERING else (435, 465))),
    ("5.3 Single Row Table heading", 495, 530),
)
