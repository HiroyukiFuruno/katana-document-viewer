"""Multi-format manifest and lockfile contract checks."""
from __future__ import annotations
import re
from pathlib import Path
from toml_compat import loads as toml_loads
from release_contract_config import *
from release_contract_target import dependency_version, selected_engines
def multi_format_manifest_errors(root: Path, _target_version: str) -> list[str]:
    workspace = toml_loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    members = workspace.get("workspace", {}).get("members", [])
    dependencies = workspace.get("workspace", {}).get("dependencies", {})
    errors: list[str] = []
    if "crates/katana-document-viewer-kuc" in members or (
        root / "crates/katana-document-viewer-kuc"
    ).exists():
        errors.append("the cross-layer katana-document-viewer-kuc crate must not exist.")
    engines = selected_engines(dependencies)
    for name, (package, version) in engines.items():
        declared = dependencies.get(name)
        if dependency_version(declared) != f"={version}":
            errors.append(f"Cargo.toml must pin {name} to ={version}.")
        if package != name and (
            not isinstance(declared, dict) or declared.get("package") != package
        ):
            errors.append(f"Cargo.toml must resolve {name} from package {package}.")
    for name, version in LINUX_SANDBOX_DEPENDENCIES.items():
        declared = dependencies.get(name)
        if dependency_version(declared) != f"={version}":
            errors.append(f"Cargo.toml must pin {name} to ={version}.")

    kuc = dependencies.get("katana-ui-core")
    if (
        not isinstance(kuc, dict)
        or dependency_version(kuc) != KUC_DECLARED_VERSION
        or "raster-host" not in kuc.get("features", [])
    ):
        errors.append(
            "workspace katana-ui-core must use the exact registry KUC "
            f"{KUC_DECLARED_VERSION} raster-host API."
        )
    if "katana-ui-core-storybook" in dependencies:
        errors.append(
            "workspace must resolve KUC through one katana-ui-core registry dependency, "
            "not a second Storybook alias."
        )

    core_manifest = toml_loads(
        (root / "crates/katana-document-viewer/Cargo.toml").read_text(encoding="utf-8")
    )
    core_dependencies = core_manifest.get("dependencies", {})
    core_kuc = core_dependencies.get("katana-ui-core")
    if dependency_version(core_kuc) != KUC_DECLARED_VERSION:
        errors.append(
            "KDV document surface must depend on the exact crates.io "
            f"katana-ui-core {KUC_DECLARED_VERSION}."
        )
    elif isinstance(core_kuc, dict) and any(key in core_kuc for key in ("path", "git", "optional")):
        errors.append("KDV document surface KUC dependency must be required and registry-only.")
    for dependency in ("eframe", "egui"):
        if dependency in core_dependencies:
            errors.append(f"KDV must remain UI-backend neutral and must not depend on {dependency}.")
    features = core_manifest.get("features", {})
    if "egui" in features:
        errors.append("KDV must not expose an egui feature.")
    return errors


def multi_format_lockfile_errors(manifest: str, lockfile: str) -> list[str]:
    packages = toml_loads(lockfile).get("package", [])
    errors: list[str] = []
    dependencies = toml_loads(manifest).get("workspace", {}).get("dependencies", {})
    selected_packages = {
        package: version for package, version in selected_engines(dependencies).values()
    }
    for name, version in {
        **selected_packages,
        **FIXED_ENGINE_TRANSITIVES,
        **LINUX_SANDBOX_DEPENDENCIES,
    }.items():
        registry_matches = [
            package
            for package in packages
            if package.get("name") == name
            and package.get("version") == version
            and package.get("source") == REGISTRY_SOURCE
            and isinstance(package.get("checksum"), str)
            and re.fullmatch(r"[0-9a-f]{64}", package["checksum"])
        ]
        if not registry_matches:
            errors.append(f"Cargo.lock must contain crates.io {name} {version} with checksum.")
    kuc_packages = [
        package for package in packages if package.get("name") == "katana-ui-core"
    ]
    if len(kuc_packages) != 1:
        errors.append("Cargo.lock must contain exactly one katana-ui-core package.")
    else:
        kuc = kuc_packages[0]
        if (
            kuc.get("version") != KUC_VERSION
            or kuc.get("source") != REGISTRY_SOURCE
            or not isinstance(kuc.get("checksum"), str)
            or not re.fullmatch(r"[0-9a-f]{64}", kuc["checksum"])
        ):
            errors.append(
                f"Cargo.lock must contain crates.io katana-ui-core {KUC_VERSION} with checksum."
            )
    if any(package.get("name") == "katana-ui-core-storybook" for package in packages):
        errors.append(
            "Cargo.lock must not contain a separate katana-ui-core-storybook package."
        )
    forbidden = sorted(
        {
            package.get("name")
            for package in packages
            if package.get("name") in FORBIDDEN_ENGINE_PACKAGES
        }
    )
    if forbidden:
        errors.append("forbidden browser/PDF engine packages are locked: " + ", ".join(forbidden) + ".")
    return errors
