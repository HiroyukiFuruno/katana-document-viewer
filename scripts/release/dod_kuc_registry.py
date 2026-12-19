"""KUC registry dependency release checks."""
from __future__ import annotations

import re

try:
    from scripts.release.dod_config_core import *
except ModuleNotFoundError:
    from dod_config_core import *

def kuc_cargo_dependency_errors(
    cargo_toml: str,
    cargo_lock: str,
    storybook_main_rs: str,
) -> list[str]:
    errors: list[str] = []
    if re.search(r"^\s*katana-ui-core-storybook\s*=", cargo_toml, re.MULTILINE):
        errors.append(
            "Cargo.toml must resolve KUC through one katana-ui-core registry dependency."
        )
    for marker in KUC_CARGO_FORBIDDEN_SIBLING_MARKERS:
        if marker in cargo_toml:
            errors.append(
                "Cargo.toml must not use sibling katana-ui-core path dependency: "
                f"{marker}."
            )
        if marker in storybook_main_rs:
            errors.append(
                "kdv-storybook main.rs must not include sibling KUC source by path: "
                f"{marker}."
            )
    for name in KUC_CARGO_DEPENDENCY_NAMES:
        dependency_lines = [
            line
            for line in cargo_toml.splitlines()
            if re.match(rf"^\s*{re.escape(name)}\s*=", line)
        ]
        if not dependency_lines:
            errors.append(
                "Cargo.toml must declare the KUC registry dependency: "
                f"{name} v{KUC_REGISTRY_VERSION}."
            )
        for line in dependency_lines:
            if re.search(r"\b(?:git|path)\s*=", line):
                errors.append(
                    f"Cargo.toml must not override registry {name} with git/path: {line.strip()}."
                )
            if not re.search(
                rf"version\s*=\s*\"=?{re.escape(KUC_REGISTRY_VERSION)}\"",
                line,
            ):
                errors.append(
                    f"Cargo.toml must pin {name} to registry v{KUC_REGISTRY_VERSION}."
                )
            if "raster-host" not in line:
                errors.append(
                    f"Cargo.toml must enable KUC {name}'s raster-host feature."
                )
        expected_lock_block = (
            "[[package]]\n"
            f'name = "{name}"\n'
            f'version = "{KUC_REGISTRY_VERSION}"\n'
            f'source = "{KUC_REGISTRY_SOURCE}"'
        )
        if expected_lock_block not in cargo_lock:
            errors.append(
                "Cargo.lock must pin KUC to the exact registry artifact for "
                f"{name} v{KUC_REGISTRY_VERSION}."
            )
        if re.search(
            rf'(?ms)^name = "{re.escape(name)}"\nversion = "[^"]+"\nsource = "(?:git\+|path\+)',
            cargo_lock,
        ):
            errors.append(f"Cargo.lock must not resolve {name} from git/path.")
    if "katana-ui-core-storybook" in cargo_lock:
        errors.append(
            "Cargo.lock must not contain the obsolete katana-ui-core-storybook package."
        )
    return errors
