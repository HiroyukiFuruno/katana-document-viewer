"""Optional bounded registry-only cache for disposable local Cargo checks."""

import os
from pathlib import Path
import platform
import shutil
import sys
import tomllib


def settings(checkout: Path, args: list[str], env: dict[str, str]) -> dict[str, str]:
    if (sys.platform not in {"darwin", "linux"} or env.get("WORKSPACE_RUST_CACHE", "1") != "1"
            or "CI" in env or any(name.startswith("SCCACHE_") for name in env)
            or {"RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER",
                "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER", "CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR",
                "CARGO_BUILD_BUILD_DIR", "CARGO_BUILD_TARGET"} & env.keys()):
        return {}
    cargo_args = args[:args.index("--")] if "--" in args else args
    if not cargo_args or cargo_args[0] not in {"check", "test", "build"} or any(
        arg.split("=", 1)[0] in {"--release", "-r", "--profile", "--target", "--target-dir", "--config", "-C"}
        for arg in cargo_args
    ):
        return {}
    cargo_home = Path(env.get("CARGO_HOME", str(Path.home() / ".cargo"))).expanduser().resolve()
    for root in [cargo_home, *(parent / ".cargo" for parent in (checkout, *checkout.parents))]:
        for name in ("config", "config.toml"):
            path = root / name
            if not path.is_file():
                continue
            try:
                config = tomllib.loads(path.read_text(encoding="utf-8"))
                if "include" in config or {"rustc-wrapper", "rustc-workspace-wrapper"} & config.get("build", {}).keys():
                    return {}
            except (OSError, ValueError, AttributeError):
                return {}
    executable = shutil.which("sccache", path=env.get("PATH"))
    if not executable:
        return {}
    machine = platform.machine()
    root = Path.home() / ".cache" / "katana" / f"sccache-{sys.platform}-{machine}"
    try:
        root.mkdir(mode=0o700, parents=True, exist_ok=True)
    except OSError:
        return {}
    return {
        "SCCACHE_DIR": str(root / "objects"),
        "SCCACHE_CACHE_SIZE": "4G" if (sys.platform, machine) == ("darwin", "arm64") else "8G",
        "SCCACHE_SERVER_UDS": str(root / "server.sock"),
        "SCCACHE_CONF": os.devnull,
        "RUSTC_WRAPPER": str(Path(__file__).with_name("registry-cache-wrapper.sh")),
        "WORKSPACE_SCCACHE": executable,
        "WORKSPACE_REGISTRY_SRC": str(cargo_home / "registry/src"),
    }
