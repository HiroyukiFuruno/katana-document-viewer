"""同一入力の完走した2周だけを比較する。"""

import argparse
import json
from pathlib import Path

LABELS = ["1-contract", "1-helper", "2-contract", "2-helper"]


def read_lines(path):
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]


def verify_cargo_outputs(receipt, stages, folder):
    # 環境変数で要求した値と Cargo metadata の実効値は独立して確認する。
    invocations = receipt.get("invocations", [])
    owner = receipt.get("owner_pid")
    if len(invocations) != len(stages) or type(owner) is not int or owner <= 0:
        raise ValueError(f"incomplete Cargo output trace in {folder}")
    for stage, event in zip(stages, invocations, strict=True):
        origin = "v8-runtime-check" if stage["label"].endswith("-helper") else None
        if (event["stage"] != origin or event["owner_pid"] != owner
                or event["package"] != "katana-document-viewer"
                or event["target"] != stage["target"] or event["build_dir"] != stage["build_dir"]):
            raise ValueError(f"unexpected Cargo invocation in {folder}: {stage['label']}")


def validated_run(folder, shared):
    inputs = read_lines(folder / "input.jsonl")
    stages = read_lines(folder / "stages.jsonl")
    matches = read_lines(folder / "matches.jsonl")
    receipt = json.loads((folder / "receipt.json").read_text(encoding="utf-8"))
    if len(inputs) != 1 or len(matches) != 2 or [s["label"] for s in stages] != LABELS:
        raise ValueError(f"incomplete run in {folder}")
    target = Path(receipt["target"])
    if (receipt["child_status"] or receipt["interrupted"] or not receipt["reclaimed"]
            or receipt["retained_bytes"] or target.exists()):
        raise ValueError(f"unfinished cleanup or failed run in {folder}")
    for index, stage in enumerate(stages):
        expected = target if shared or index % 2 == 0 else target / "independent"
        if stage["exit"] or {stage["target"], stage["build_dir"]} != {str(expected)}:
            raise ValueError(f"invalid stage or output in {folder}: {stage['label']}")
        footprint = stage["footprint"]
        if footprint["min_duplicate_size"] != 65536 or not footprint["left"]["file_count"]:
            raise ValueError(f"unexpected measurement in {folder}")
        has_second = bool(footprint["right"]["file_count"])
        if has_second != (not shared and index > 0):
            raise ValueError(f"unexpected second output in {folder}")
        if index % 2:
            pairs = matches[index // 2]
            if (stage["duplicate_count"] != len(pairs)
                    or footprint["duplicate_bytes"] != sum(pair["bytes"] for pair in pairs)):
                raise ValueError(f"inconsistent duplicate accounting in {folder}")
    verify_cargo_outputs(receipt, stages, folder)
    return inputs[0], stages


def summary(stages):
    peak = max(max(s["sampled_peak"], s["footprint"]["total"]["effective_bytes"]) for s in stages)
    return {
        "peak_observed_bytes": peak,
        "duplicate_bytes": max(s["footprint"]["duplicate_bytes"] for s in stages),
        "seconds": {s["label"]: s["seconds"] for s in stages},
        "total_command_seconds": round(sum(s["seconds"] for s in stages), 3),
        "retained_bytes": 0,
    }


def compare(separate, shared):
    baseline, before = validated_run(separate, False)
    candidate, after = validated_run(shared, True)
    if baseline != candidate or [s["command"] for s in before] != [s["command"] for s in after]:
        raise ValueError("sources, compiler, flags, jobs or commands differ")
    return {"inputs": baseline, "separate": summary(before), "shared": summary(after)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("separate", type=Path)
    parser.add_argument("shared", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(compare(args.separate, args.shared), sort_keys=True, indent=2))
    except (OSError, KeyError, TypeError, ValueError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
