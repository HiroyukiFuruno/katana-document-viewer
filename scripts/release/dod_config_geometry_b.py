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
    ("alignment table rows", 365, 465, 3, 3),
)
# WHY: 基本表の参照外周は 722×185、横6本・縦4本の1px罫線は 5048px。
# 旧基準と同じ±150pxを許容し、倍率2の端数で欠けた参照画素は補完して扱う。
REQUIRED_ACCEPTANCE_TABLE_GRID_COMPONENTS = (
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
REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_ICON_CELLS = (
    ("pan-up", 28, 0, 26, 20, 20, 120),
    ("zoom-in", 58, 0, 28, 20, 45, 160),
    ("pan-left", 0, 24, 22, 28, 20, 120),
    ("reset-view", 26, 22, 30, 30, 80, 250),
    ("pan-right", 62, 24, 22, 28, 20, 120),
    ("trackpad-help", 0, 52, 22, 38, 40, 260),
    ("pan-down", 28, 56, 26, 24, 20, 120),
    ("zoom-out", 58, 54, 30, 28, 45, 180),
)
REQUIRED_ACCEPTANCE_DIAGRAM_CONTROL_STRIP_REGIONS = (
    (
        ROOT / "target/kdv-storybook-window-diagram-smoke-hover-reset-view.png",
        "Mermaid top-right control strip",
        1160,
        145,
        110,
        150,
    ),
    (
        ROOT / "target/kdv-storybook-window-drawio-diagram-smoke-hover-reset-view.png",
        "Draw.io top-right control strip",
        1160,
        145,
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
        170,
        200,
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
        304,
        334,
        375,
        435,
        500,
        590,
        1_400,
        2_100,
    ),
)
REQUIRED_ACCEPTANCE_LINK_UNDERLINE_BANDS = (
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
