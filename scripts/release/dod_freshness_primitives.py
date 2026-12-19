"""Timestamp-based acceptance freshness predicates."""
from __future__ import annotations

from datetime import datetime, timezone

try:
    from scripts.release.dod_config_core import CONFIRMED_AT_RE
except ModuleNotFoundError:
    from dod_config_core import CONFIRMED_AT_RE

def acceptance_artifact_source_freshness_errors_from_mtimes(
    *, artifact_mtimes: dict[str, float], source_mtimes: dict[str, float]
) -> list[str]:
    if not artifact_mtimes or not source_mtimes:
        return []
    newest_source_mtime = max(source_mtimes.values())
    stale_artifacts = [
        path for path, mtime in artifact_mtimes.items() if mtime < newest_source_mtime
    ]
    if not stale_artifacts:
        return []
    newest_sources = [
        path for path, mtime in source_mtimes.items() if mtime == newest_source_mtime
    ]
    stale_preview = ", ".join(stale_artifacts[:5])
    if len(stale_artifacts) > 5:
        stale_preview += f", ... ({len(stale_artifacts)} total)"
    return [
        "acceptance artifact is older than required source file(s): "
        f"newest source {', '.join(newest_sources[:3])}; stale artifact(s) "
        f"{stale_preview}. Regenerate artifacts with "
        "`/opt/homebrew/bin/rtk just storybook-release-acceptance-artifacts`."
    ]


def acceptance_artifact_freshness_errors_from_mtimes(
    confirmed_at: str, path_mtimes: dict[str, float]
) -> list[str]:
    confirmed_datetime = parse_confirmed_at(confirmed_at)
    if confirmed_datetime is None:
        return []
    newer_artifacts: list[str] = []
    for path, mtime in path_mtimes.items():
        modified_at = datetime.fromtimestamp(mtime, tz=timezone.utc)
        if modified_at > confirmed_datetime:
            newer_artifacts.append(path)
    if not newer_artifacts:
        return []
    return [
        "acceptance evidence confirmed_at is older than review artifact/source file(s): "
        + ", ".join(newer_artifacts)
        + ". Regenerate artifacts, review `just storybook`, then record acceptance time."
    ]


def parse_confirmed_at(value: str) -> datetime | None:
    if not CONFIRMED_AT_RE.fullmatch(value):
        return None
    normalized = value.replace("Z", "+00:00")
    return datetime.fromisoformat(normalized).astimezone(timezone.utc)


def confirmed_at_future_error(
    confirmed_at: str, *, now: datetime | None = None
) -> str | None:
    confirmed_datetime = parse_confirmed_at(confirmed_at)
    if confirmed_datetime is None:
        return None
    current = now or datetime.now(timezone.utc)
    if confirmed_datetime > current:
        return "acceptance evidence confirmed_at must not be in the future."
    return None
