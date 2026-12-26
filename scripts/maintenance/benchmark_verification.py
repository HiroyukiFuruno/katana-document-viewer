"""同じ V8 実リンク検査で、出力の分離と一連の再利用を比較する。"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import time

from verification_footprint import measure

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
VERIFY = runpy.run_path(str(HERE / "rust-verify.py"))
DIRECT = ["scripts/maintenance/cargo-guard", "test", "-p", "katana-document-viewer",
          "--test", "v8_runtime_link_contract", "--locked", "--", "--test-threads=1"]
HELPER = ["just", "v8-runtime-check"]
TARGET_KEYS = ("CARGO_TARGET_DIR", "CARGO_BUILD_TARGET_DIR", "CARGO_BUILD_BUILD_DIR")


def inputs():
    files = subprocess.check_output(["git", "ls-files", "-z", "--", "Cargo.*",
                                     "crates/katana-document-viewer", "tools/kdv-storybook"]).split(b"\0")
    digest = hashlib.sha256()
    for name in sorted(filter(None, files)):
        digest.update(name + b"\0" + Path(os.fsdecode(name)).read_bytes())
    return {"sources": digest.hexdigest(), "rustc": subprocess.check_output(["rustc", "-Vv"], text=True),
            "flags": os.environ["RUSTFLAGS"], "jobs": os.environ["CARGO_BUILD_JOBS"]}


def record(path, value):
    with path.open("a", encoding="utf-8") as log:
        log.write(json.dumps(value, sort_keys=True) + "\n")


def check_stage(root, output, label, command, environment):
    log = output / f"{label}.log"
    start = time.monotonic()
    peak = 0
    with log.open("x") as stream:
        child = subprocess.Popen(command, env=environment, stdout=stream, stderr=subprocess.STDOUT)
        while True:
            try:
                status = child.wait(timeout=10)
                break
            except subprocess.TimeoutExpired:
                # ビルド中の増減は参考値。確定値は Cargo の終了後に同じ inode を一度ずつ集計する。
                snapshot = subprocess.run(["du", "-sk", str(root)], capture_output=True, text=True)
                if not snapshot.returncode:
                    peak = max(peak, int(snapshot.stdout.split()[0]) * 1024)
    elapsed = time.monotonic() - start
    if status:
        raise RuntimeError(f"{label}: exit {status}, see {log}")
    return {"label": label, "command": command, "seconds": round(elapsed, 3),
            "target": environment["CARGO_TARGET_DIR"], "build_dir": environment["CARGO_BUILD_BUILD_DIR"],
            "sampled_peak": peak, "exit": status}


def run_pair(mode, output):
    root = Path(os.environ["CARGO_TARGET_DIR"])
    assert all(Path(os.environ[key]) == root for key in TARGET_KEYS)
    other = root / "independent"
    identity = inputs()
    record(output / "input.jsonl", identity)
    hashes = {}
    for cycle in (1, 2):
        for stage, command in [("contract", DIRECT), ("helper", HELPER)]:
            env = os.environ.copy()
            # 対照実験でも checkout の target には書かず、独立出力を同一の回収対象内に閉じ込める。
            if mode == "separate" and stage == "helper":
                env.update({key: str(other) for key in TARGET_KEYS})
            result = check_stage(root, output, f"{cycle}-{stage}", command, env)
            record(output / "commands.jsonl", result)
            footprint = measure(root / "debug", other / "debug", cache=hashes)
            pairs = footprint.pop("duplicate_pairs")
            result.update(footprint=footprint, duplicate_count=len(pairs))
            record(output / "stages.jsonl", result)
            if stage == "helper":
                record(output / "matches.jsonl", pairs)
    if inputs() != identity:
        raise RuntimeError("source changed during verification")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("separate", "shared"))
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    os.chdir(ROOT)
    if os.environ.get("KDV_MEASURE_PARENT") == str(os.getppid()):
        run_pair(args.mode, output)
        return 0
    if os.name != "posix" or VERIFY["EXTERNAL"].intersection(os.environ) or VERIFY["configured_output"](ROOT):
        parser.error("requires a fresh local POSIX verification with no external output overrides")
    output.mkdir(parents=True, exist_ok=False)
    os.environ.update(KDV_MEASURE_PARENT=str(os.getpid()), RUSTFLAGS="-D warnings",
                      WORKSPACE_RUST_CACHE="0", CARGO_BUILD_JOBS="4")
    receipt = output / "receipt.json"
    command = [sys.executable, str(Path(__file__).resolve()), args.mode, str(output)]
    status = VERIFY["verify"](command, Path(tempfile.gettempdir()).resolve(), receipt)
    report = json.loads(receipt.read_text())
    if not report.get("reclaimed") or Path(report["target"]).exists():
        raise RuntimeError("verification output not reclaimed")
    return status


if __name__ == "__main__":
    sys.exit(main())
