"""Storybook acceptance DoD configuration."""
from __future__ import annotations

import re

try:
    from scripts.release.dod_config_core import *
    from scripts.release.dod_config_paths import *
    from scripts.release.dod_config_metrics import *
    from scripts.release.dod_config_reference import *
except ModuleNotFoundError:
    from dod_config_core import *
    from dod_config_paths import *
    from dod_config_metrics import *
    from dod_config_reference import *
INCOMPLETE_MARKERS = [
    "DoD全体は未完了",
    "v0.2.0 goal 全体はまだ完了扱いにしない",
    "未完了とする",
]
NATIVE_FULLSCREEN_LEDGER_FILES = (
    USER_FEEDBACK,
    REMAINING_PLAN,
    STORYBOOK_USER_ACCEPTANCE,
)
NATIVE_FULLSCREEN_STALE_LEDGER_PATTERNS = (
    re.compile(r"native fullscreen host へ同期"),
    re.compile(r"(?:OS|macOS|live OS) window(?: backend)? に反映するだけ"),
    re.compile(r"native fullscreen sync の修正"),
    re.compile(r"host boundary として実装した"),
    re.compile(r"toggleFullScreen:` を送る"),
)
NATIVE_FULLSCREEN_LEDGER_ALLOW_MARKERS = (
    "historical",
    "superseded",
    "撤回",
    "反する",
    "禁止",
    "削除",
    "除去",
    "戻した",
    "削除済み",
    "変換しない",
    "呼ばない",
    "反映しない",
    "直接実行しない",
    "no longer",
    "removed",
    "without OS window side effects",
    "must not",
)
HEADLESS_LIVE_ACCEPTANCE_CURRENT_REQUIRED_TOKENS = (
    "headless live-acceptance artifact",
    "KUC 実 UI tree",
    "Dark toggle typed action",
    "human acceptance の代替ではない",
)
HEADLESS_LIVE_ACCEPTANCE_CURRENT_STALE_PATTERNS = (
    re.compile(r"live OS artifact"),
    re.compile(r"CoreGraphics"),
    re.compile(r"screencapture"),
)
