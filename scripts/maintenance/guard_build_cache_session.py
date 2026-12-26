"""検証中だけ共有する出力の所有権と実効パスを管理する。"""
from contextlib import ExitStack, contextmanager
import json
import os
from pathlib import Path
import time
import tomllib

OWNER = "KDV_RUST_VERIFY_OWNER"
TRACE = "KDV_RUST_VERIFY_TRACE"
STAGE = "KDV_RUST_VERIFY_STAGE"
PREFIX = "kdv-rust-verify-"
MARKER = ".kdv-verification.json"
TARGET_KEYS = ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR")
PROTECTED_REFS = "CARGO_CAPACITY_PROTECTED_REFS"


def protected_outputs(environment: dict[str, str]) -> list[str]:
    paths = json.loads(environment.get(PROTECTED_REFS, "[]"))
    if not isinstance(paths, list) or any(not isinstance(path, str) or not Path(path).is_absolute() for path in paths):
        raise ValueError(f"{PROTECTED_REFS} must contain absolute paths")
    return paths


def configured_output(cwd: Path) -> bool:
    # Cargo の include 内の指定も、利用者が所有する可能性がある。
    home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")).expanduser()
    for root in (home, *((parent / ".cargo") for parent in (cwd, *cwd.parents))):
        for name in ("config", "config.toml"):
            path = root / name
            if not path.is_file():
                continue
            config = tomllib.loads(path.read_text(encoding="utf-8"))
            if "include" in config or {"target-dir", "build-dir"} & config.get("build", {}).keys():
                return True
    return False


def share_lease(descriptor: int, lease: Path, environment: dict[str, str]) -> None:
    import fcntl

    info = os.fstat(descriptor)
    fcntl.flock(descriptor, fcntl.LOCK_SH)
    environment[OWNER] = json.dumps({
        "pid": os.getpid(), "lease": str(lease),
        "device": info.st_dev, "inode": info.st_ino,
    })


def check_lease(descriptor: int, owner: dict) -> None:
    identity = (owner["device"], owner["inode"])
    for info in (os.fstat(descriptor), Path(owner["lease"]).lstat()):
        if identity != (info.st_dev, info.st_ino):
            raise RuntimeError("verification lease changed during acquisition")


def output_owner(target: Path):
    # 親と別に同じ target を指定した呼び出しでも利用中のロックを取る。
    if OWNER in os.environ:
        owner = json.loads(os.environ[OWNER])
        if target.is_relative_to(Path(owner["lease"]).parent / "target"):
            return owner
    directory = target.parent
    if target.name != "target" or not directory.name.startswith(PREFIX):
        return None
    marker = directory / MARKER
    if not marker.is_file():
        return None
    record = json.loads(marker.read_text())
    info = directory.lstat()
    if (record["version"] != 1 or record["directory"] != str(directory)
            or record["identity"] != [info.st_dev, info.st_ino]
            or record["owner"]["lease"] != str(directory / ".lease")):
        raise RuntimeError("invalid verification ownership record")
    return record["owner"]


@contextmanager
def borrowing_output():
    """別セッション化で親から受け継いだ FD が閉じても、利用者自身が回収を防ぐ。"""
    if os.name != "posix":
        yield
        return
    import fcntl

    targets = {Path(os.environ[key]).resolve() for key in TARGET_KEYS if key in os.environ}
    with ExitStack() as stack:
        for target in sorted(targets):
            owner = output_owner(target)
            if owner is None:
                continue
            descriptor = os.open(owner["lease"], os.O_RDONLY | os.O_NOFOLLOW)
            stack.callback(os.close, descriptor)
            fcntl.flock(descriptor, fcntl.LOCK_SH | fcntl.LOCK_NB)
            check_lease(descriptor, owner)
        yield


def record_output(command: list[str], metadata: dict) -> None:
    if TRACE not in os.environ:
        return
    target = metadata["target_directory"]
    owner = output_owner(Path(target).resolve()) or {}
    package = next((command[i + 1] for i, arg in enumerate(command[:-1]) if arg in {"-p", "--package"}), None)
    record = {
        "time_ns": time.time_ns(), "pid": os.getpid(), "ppid": os.getppid(),
        "stage": os.environ.get(STAGE), "owner_pid": owner.get("pid"),
        "external_root": os.environ.get("RUST_VERIFY_SCRATCH_DIR"),
        "target": target, "build_dir": metadata.get("build_directory") or target,
        "package": package, "workspace": "--workspace" in command,
        "toolchain": os.environ.get("RUSTUP_TOOLCHAIN"), "all_features": "--all-features" in command,
    }
    with Path(os.environ[TRACE]).open("a", encoding="utf-8") as log:
        log.write(json.dumps(record, sort_keys=True) + "\n")
