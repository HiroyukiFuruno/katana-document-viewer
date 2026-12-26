from __future__ import annotations
import argparse
import copy
import json
import tempfile
from pathlib import Path
from verify_multi_format_scorecard_fixture_validation import expect_invalid
from verify_multi_format_scorecard_fixture_validation import sample_document
from verify_multi_format_scorecard_score_validation import validate


def self_test() -> None:
    valid = sample_document()
    validate(valid)
    validate(valid, require_approved=True)

    relaxed = copy.deepcopy(valid)
    relaxed["acceptance"]["minimum_score"] = 79
    expect_invalid(relaxed, "acceptance contract")

    bad_total = copy.deepcopy(valid)
    bad_total["candidates"]["pdf"]["score"]["total"] = 99
    expect_invalid(bad_total, "does not equal")

    failing_recommendation = copy.deepcopy(valid)
    failing_recommendation["candidates"]["pptx"]["hard_gate"] = "fail_layout"
    expect_invalid(failing_recommendation, "must pass every hard gate")

    failing_approval = copy.deepcopy(valid)
    failing_approval["candidates"]["xlsx"]["decision"] = "approved"
    failing_approval["candidates"]["xlsx"]["hard_gate"] = "fail_security"
    expect_invalid(failing_approval, "must pass every hard gate")

    pending = copy.deepcopy(valid)
    pending["proposed_selection"]["approval_status"] = "pending"
    expect_invalid(pending, "not been explicitly approved", require_approved=True)

    selected_failure = copy.deepcopy(valid)
    selected_failure["candidates"]["xlsx"]["hard_gate"] = "conditional_security"
    selected_failure["candidates"]["xlsx"]["decision"] = "recommended_after_security_adapter"
    expect_invalid(selected_failure, "has not passed every hard gate", require_approved=True)

    with tempfile.TemporaryDirectory() as directory:
        path = Path(directory) / "scorecard.json"
        path.write_text(json.dumps(valid), encoding="utf-8")
        validate(json.loads(path.read_text(encoding="utf-8")), require_approved=True)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--evidence",
        type=Path,
        default=Path(
            "openspec/changes/v0-5-0-multi-format-viewer/evidence/benchmark-summary.json"
        ),
    )
    parser.add_argument("--require-approved", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        self_test()
        print("multi-format scorecard self-test passed")
        return

    try:
        document = json.loads(args.evidence.read_text(encoding="utf-8"))
        validate(document, require_approved=args.require_approved)
    except (OSError, json.JSONDecodeError, ValueError) as error:
        parser.exit(1, f"multi-format scorecard failed: {error}\n")
    mode = "release" if args.require_approved else "evidence"
    print(f"multi-format scorecard {mode} gate passed: {args.evidence}")
