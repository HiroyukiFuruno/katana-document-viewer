from __future__ import annotations
import hashlib
import tarfile
import tomllib
from pathlib import Path
from typing import Any
from build_candidate_registry_common import CRATES_IO_INDEX_URL, LOOPBACK_URL_RE, MAX_ARCHIVE_MEMBERS, MAX_ARCHIVE_UNPACKED_BYTES, MAX_CRATE_BYTES, MAX_MANIFEST_BYTES
from build_candidate_registry_input_validation import RegistryError
from build_candidate_registry_input_validation import package_features
from build_candidate_registry_input_validation import validate_boolean
from build_candidate_registry_input_validation import validate_feature_list
from build_candidate_registry_input_validation import validate_loopback_url
from build_candidate_registry_input_validation import validate_name
from build_candidate_registry_input_validation import validate_requirement
from build_candidate_registry_input_validation import validate_version
from build_candidate_registry_output import write_registry


def file_sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def resolve_crate_path(path: Path) -> Path:
    if path.is_symlink():
        raise RegistryError(f"crate path must not be a symlink: {path}")
    resolved = path.resolve()
    if not resolved.is_file():
        raise RegistryError(f"crate path must be a regular file: {path}")
    return resolved


def validate_archive_member(member: tarfile.TarInfo) -> None:
    parts = Path(member.name).parts
    if not member.name or member.name.startswith("/") or any(part in ("", ".", "..") for part in parts):
        raise RegistryError(f"unsafe archive member path: {member.name!r}")
    if not (member.isfile() or member.isdir()):
        raise RegistryError(f"unsupported archive member type: {member.name!r}")


def read_manifest(crate: Path, requested_name: str | None, requested_version: str | None) -> tuple[str, str, dict[str, Any]]:
    if not crate.is_file() or crate.is_symlink():
        raise RegistryError(f"crate path must be a regular file: {crate}")
    if crate.stat().st_size > MAX_CRATE_BYTES:
        raise RegistryError(f"crate exceeds {MAX_CRATE_BYTES} byte input limit")
    try:
        with tarfile.open(crate, mode="r:gz") as archive:
            manifest_bytes: bytes | None = None
            member_count = 0
            unpacked_bytes = 0
            for member in archive:
                member_count += 1
                if member_count > MAX_ARCHIVE_MEMBERS:
                    raise RegistryError(f"crate exceeds {MAX_ARCHIVE_MEMBERS} archive member limit")
                validate_archive_member(member)
                if member.isfile():
                    unpacked_bytes += member.size
                    if unpacked_bytes > MAX_ARCHIVE_UNPACKED_BYTES:
                        raise RegistryError(
                            f"crate exceeds {MAX_ARCHIVE_UNPACKED_BYTES} byte unpacked limit"
                        )
                if member.name.count("/") == 1 and member.name.endswith("/Cargo.toml"):
                    if manifest_bytes is not None:
                        raise RegistryError("crate must contain exactly one normalized top-level Cargo.toml")
                    if member.size > MAX_MANIFEST_BYTES:
                        raise RegistryError(f"Cargo.toml exceeds {MAX_MANIFEST_BYTES} byte limit")
                    manifest_file = archive.extractfile(member)
                    if manifest_file is None:
                        raise RegistryError("could not read Cargo.toml from crate")
                    manifest_bytes = manifest_file.read(MAX_MANIFEST_BYTES + 1)
                    if len(manifest_bytes) > MAX_MANIFEST_BYTES:
                        raise RegistryError(f"Cargo.toml exceeds {MAX_MANIFEST_BYTES} byte limit")
            if manifest_bytes is None:
                raise RegistryError("crate must contain exactly one normalized top-level Cargo.toml")
            manifest = tomllib.loads(manifest_bytes.decode("utf-8"))
    except (UnicodeDecodeError, tarfile.TarError, tomllib.TOMLDecodeError) as error:
        raise RegistryError(f"invalid crate archive or normalized Cargo.toml: {error}") from error

    package = manifest.get("package")
    if not isinstance(package, dict) or not isinstance(package.get("name"), str) or not isinstance(package.get("version"), str):
        raise RegistryError("normalized Cargo.toml lacks package.name/package.version")
    package_name = validate_name(package["name"])
    package_version = validate_version(package["version"])
    name = validate_name(requested_name) if requested_name is not None else package_name
    version = validate_version(requested_version) if requested_version is not None else package_version
    if name != package_name or version != package_version:
        raise RegistryError("requested package identity does not match normalized Cargo.toml")
    return name, version, manifest


def dependency_entries(manifest: dict[str, Any]) -> list[dict[str, Any]]:
    entries: list[dict[str, Any]] = []

    def add_table(table: Any, kind: str, target: str | None = None) -> None:
        if table is None:
            return
        if not isinstance(table, dict):
            raise RegistryError(f"{kind} dependency table must be a TOML table")
        for name, specification in table.items():
            dependency_name = validate_name(name)
            if isinstance(specification, str):
                options: dict[str, Any] = {}
                requirement = specification
            elif isinstance(specification, dict):
                options = specification
                requirement = options.get("version")
            else:
                raise RegistryError(f"dependency {dependency_name!r} must be a string or TOML table")
            requirement = validate_requirement(requirement, f"dependency {dependency_name!r}")
            if any(key in options for key in ("path", "git", "registry", "registry-index")):
                raise RegistryError(f"dependency {dependency_name!r} uses a non-crates.io source")
            features = validate_feature_list(options.get("features", []), f"dependency {dependency_name!r} features")
            entry = {
                "name": dependency_name,
                "req": requirement,
                "features": features,
                "optional": validate_boolean(options.get("optional"), f"dependency {dependency_name!r} optional", False),
                "default_features": validate_boolean(
                    options.get("default-features"),
                    f"dependency {dependency_name!r} default-features",
                    True,
                ),
                "target": target,
                "kind": kind,
                "registry": CRATES_IO_INDEX_URL,
            }
            package_name = options.get("package")
            if package_name is not None:
                package_name = validate_name(package_name)
                entry["package"] = package_name
            entries.append(entry)

    for table_name, kind in (("dependencies", "normal"), ("dev-dependencies", "dev"), ("build-dependencies", "build")):
        add_table(manifest.get(table_name), kind)
    targets = manifest.get("target", {})
    if not isinstance(targets, dict):
        raise RegistryError("target dependency table must be a TOML table")
    for target, target_table in targets.items():
        if not isinstance(target, str) or not isinstance(target_table, dict):
            raise RegistryError("target dependency entries must be TOML tables")
        for table_name, kind in (("dependencies", "normal"), ("dev-dependencies", "dev"), ("build-dependencies", "build")):
            add_table(target_table.get(table_name), kind, target)
    return entries


def build_registry(crate: Path, output: Path, name: str | None, version: str | None, base_url: str) -> dict[str, Any]:
    package_name, package_version, manifest = read_manifest(crate, name, version)
    base_match = LOOPBACK_URL_RE.fullmatch(base_url)
    if base_match is None:
        raise RegistryError("base URL must be exactly http://127.0.0.1:<port>")
    validate_loopback_url(base_url, int(base_match.group(1)))
    if not output.is_absolute():
        raise RegistryError("output directory must be an absolute path")
    if output.is_symlink():
        raise RegistryError("output directory must not be a symlink")
    if output.exists():
        raise RegistryError("output directory must not already exist")
    if not output.parent.is_dir():
        raise RegistryError("output parent directory must already exist")
    digest = file_sha256(crate)
    config = {
        "dl": f"{base_url.rstrip('/')}/crates/{{crate}}/{{version}}/download",
        "api": f"{base_url.rstrip('/')}/api/v1",
    }
    metadata = {
        "name": package_name,
        "vers": package_version,
        "deps": dependency_entries(manifest),
        "cksum": digest,
        "features": package_features(manifest),
        "yanked": False,
    }
    package = manifest["package"]
    if package.get("links") is not None:
        if not isinstance(package["links"], str):
            raise RegistryError("package links must be a string")
        metadata["links"] = package["links"]
    if package.get("rust-version") is not None:
        if not isinstance(package["rust-version"], str):
            raise RegistryError("package rust-version must be a string")
        metadata["rust_version"] = package["rust-version"]

    return write_registry(output, package_name, package_version, config, metadata, crate, digest)
