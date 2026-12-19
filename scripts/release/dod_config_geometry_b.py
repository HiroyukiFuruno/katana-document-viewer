"""Storybook acceptance DoD configuration."""
from __future__ import annotations
try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_config_paths import *
    from scripts.release.dod_config_metrics import *
    from scripts.release.dod_config_geometry_a import *
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_config_paths import *
    from dod_config_metrics import *
    from dod_config_geometry_a import *
REQUIRED_ACCEPTANCE_TABLE_SECTION_ROW_COUNTS = (
    ("basic table rows", 100, 290, 5, 5),
    ("alignment table rows", *((357, 457) if LINUX_RENDERING else (365, 465)), 3, 3),
)
# WHY: 基本表の参照外周は 722×185、横6本・縦4本の1px罫線は 5048px。
# 旧基準と同じ±150pxを許容し、倍率2の端数で欠けた参照画素は補完して扱う。
MACOS_TABLE_GRID_COMPONENTS = (
    (
        ROOT / "target/acceptance/text-regression-crops/table-section.png",
        "basic table grid",
        0,
        4,
        98,
        102,
        722,
        726,
        182,
        188,
        4_898,
        5_198,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/table-section.png",
        "alignment table grid",
        0,
        4,
        359,
        365,
        722,
        726,
        108,
        114,
        3_300,
        3_700,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/table-section.png",
        "single-row table grid",
        0,
        4,
        546,
        552,
        722,
        726,
        55,
        61,
        2_200,
        2_500,
    ),
)
# Linux の表位置は独立参照の y=338, 591, 772 を y=238 起点に変換。
# 先頭表は表示領域の上端60 + 表のスクロール位置120 - 切り抜き上端80 = 100。
LINUX_TABLE_GRID_COMPONENTS = (
    (*MACOS_TABLE_GRID_COMPONENTS[0][:2], 0, 4, 98, 102, 722, 726, 177, 183, 4_898, 5_198),
    (*MACOS_TABLE_GRID_COMPONENTS[1][:2], 0, 4, 350, 356, 722, 726, 105, 111, 3_300, 3_700),
    (*MACOS_TABLE_GRID_COMPONENTS[2][:2], 0, 4, 531, 537, 722, 726, 53, 59, 2_200, 2_500),
)
REQUIRED_ACCEPTANCE_TABLE_GRID_COMPONENTS = (
    LINUX_TABLE_GRID_COMPONENTS if LINUX_RENDERING else MACOS_TABLE_GRID_COMPONENTS
)
# ボタン全体と、ホバーの外枠を含まないリセット記号を別々に検査する。
REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_ICON_CELLS = (
    ("pan-up", 38, 1, 28, 28, 20, 120),
    ("zoom-in", 68, 1, 28, 28, 45, 160),
    ("pan-left", 8, 31, 28, 28, 20, 120),
    ("reset-view", 38, 31, 28, 28, 80, 250),
    ("reset-glyph", 42, 35, 20, 20, 40, 120),
    ("pan-right", 68, 31, 28, 28, 20, 120),
    ("trackpad-help", 8, 61, 28, 28, 40, 260),
    ("pan-down", 38, 61, 28, 28, 20, 120),
    ("zoom-out", 68, 61, 28, 28, 45, 180),
)
REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_STRIP_REGIONS = (
    (
        ROOT / "target/kdv-storybook-window-diagram-smoke-hover-reset-view.png",
        "Mermaid top-right control strip",
        1160,
        135,
        110,
        150,
    ),
    (
        ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-hover-reset-view.png",
        "Draw.io top-right control strip",
        1160,
        135,
        110,
        150,
    ),
)
REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_STRIP_CELL_THRESHOLDS = {
    command: (min_pixels, max_pixels)
    for command, _, _, _, _, min_pixels, max_pixels in (
        REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_ICON_CELLS
    )
} | {
    "trackpad-help": (40, 260),
}
REQUIRED_ACCEPTANCE_HTML_CENTER_TEXT_BANDS = (
    (
        ROOT / "target/acceptance/text-regression-crops/html-margin-center.png",
        "centered HTML heading",
        *((146, 176) if LINUX_RENDERING else (170, 200)),
        380,
        410,
        150,
        190,
        700,
        1_050,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/html-margin-center.png",
        "centered HTML paragraph",
        *((277, 307) if LINUX_RENDERING else (304, 334)),
        375,
        435,
        500,
        590,
        1_400,
        2_100,
    ),
)
MACOS_LINK_UNDERLINE_BANDS = (
    (
        ROOT / "target/acceptance/text-regression-crops/language-link.png",
        300,
        370,
        24,
        44,
        35,
        60,
        140,
        340,
        35,
    ),
    (
        ROOT / "target/acceptance/text-regression-crops/wide-title-link-html.png",
        760,
        850,
        90,
        115,
        35,
        60,
        140,
        380,
        35,
    ),
)
LINUX_LINK_UNDERLINE_BANDS = (
    (*MACOS_LINK_UNDERLINE_BANDS[0][:3], 20, 40, *MACOS_LINK_UNDERLINE_BANDS[0][5:]),
    MACOS_LINK_UNDERLINE_BANDS[1],
)
REQUIRED_ACCEPTANCE_LINK_UNDERLINE_BANDS = (
    LINUX_LINK_UNDERLINE_BANDS if LINUX_RENDERING else MACOS_LINK_UNDERLINE_BANDS
)
