"""Source and artifact set construction for the acceptance receipt contract."""

from __future__ import annotations

import importlib.util
import subprocess
from pathlib import Path

try:
    from scripts.release.justfile_source import effective_justfile_sources
except ModuleNotFoundError:
    from justfile_source import effective_justfile_sources

ROOT = Path(__file__).resolve().parents[2]
_SPEC = importlib.util.spec_from_file_location(
    "assert_viewer_recovery_dod", Path(__file__).with_name("assert-viewer-recovery-dod.py")
)
DOD = importlib.util.module_from_spec(_SPEC)
assert _SPEC.loader is not None
_SPEC.loader.exec_module(DOD)
SELF_SOURCES = (
    Path(__file__).with_name("acceptance_provenance_contract.py"),
    Path(__file__).with_name("acceptance_provenance.py"),
    Path(__file__),
)
JUSTFILE_SOURCES = (
    *effective_justfile_sources(ROOT / "Justfile"),
)
CAPTURE_SCRIPTS = (
    ROOT / "scripts/release/generate-storybook-acceptance-artifact.sh",
    ROOT / "scripts/release/storybook-acceptance-setup.sh",
    ROOT / "scripts/release/storybook-acceptance-validators.sh",
    ROOT / "scripts/release/storybook-acceptance-generate.sh",
    ROOT / "scripts/release/storybook-acceptance-crops.sh",
    ROOT / "scripts/release/storybook-acceptance-manifest.sh",
    ROOT / "scripts/release/generate-storybook-live-acceptance-artifact.sh",
    ROOT / "scripts/release/verify-live-acceptance-png.py",
)
TRACKED_SOURCE_DIRS = ("assets/fixtures", "assets/reference", "crates", "tools", ".cargo", "scripts")


def tracked_files(root: Path) -> list[Path]:
    result = subprocess.run(
        ["git", "-C", str(root), "ls-files", "-z", "--", *TRACKED_SOURCE_DIRS],
        check=True,
        stdout=subprocess.PIPE,
    )
    return [root / item for item in result.stdout.decode().split("\0") if item]


def tracked_rust_sources(root: Path) -> list[Path]:
    found: list[Path] = []
    for source_root in DOD.REQUIRED_ACCEPTANCE_SOURCE_CODE_ROOTS:
        relative = source_root.resolve().relative_to(root.resolve())
        result = subprocess.run(
            ["git", "-C", str(root), "ls-files", "-z", "--", str(relative)],
            check=True,
            stdout=subprocess.PIPE,
        )
        found.extend(root / item for item in result.stdout.decode().split("\0") if item.endswith(".rs"))
    return found


def production_source_set(root: Path = ROOT) -> list[Path]:
    paths = [root / "Cargo.toml", root / "Cargo.lock", *CAPTURE_SCRIPTS, *SELF_SOURCES]
    paths.extend(root / path.relative_to(ROOT) for path in JUSTFILE_SOURCES)
    paths.extend(DOD.REQUIRED_ACCEPTANCE_SOURCE_CODE_PATHS)
    paths.extend(tracked_rust_sources(root))
    for source_root in DOD.REQUIRED_ACCEPTANCE_SOURCE_CODE_ROOTS:
        paths.extend(source_root.rglob("*.rs"))
    paths.extend(tracked_files(root))
    missing = sorted({str(path.resolve()) for path in paths if not path.is_file()})
    if missing:
        raise ValueError(f"required source file is missing: {missing[0]}")
    return sorted({path.resolve() for path in paths})


def production_artifact_set() -> list[Path]:
    return sorted({path.resolve() for path in DOD.required_acceptance_file_paths()})
