"""Source-bound local verification receipts and admission control.

The receipt is written only by this command.  A successful stage is valid only
for the exact current source digest, so a later source edit cannot reuse it to
start an expensive verification step.
"""
from __future__ import annotations
SCHEMA_VERSION = 1
EXCLUDED_PREFIXES = (".git/", "target/", "tmp/")
STAGE_COMMANDS: dict[str, tuple[str, ...]] = {
    "coverage-preflight": ("just", "coverage-preflight"),
    "check": ("just", "_check"),
    "coverage": ("just", "_coverage"),
}
STAGE_PREREQUISITES: dict[str, tuple[str, ...]] = {
    "coverage-preflight": (),
    "check": (),
    # CIのcoverage workflowは既存の個別checkを実行済みであり、ここで全checkを
    # 重複実行しない。リリース工程は `admit --require check --require coverage` を使う。
    "coverage": ("coverage-preflight",),
}
