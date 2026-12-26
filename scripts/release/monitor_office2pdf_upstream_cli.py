from __future__ import annotations
import argparse
import json
import tempfile
import tomllib
from pathlib import Path
from monitor_office2pdf_upstream_common import REGISTRY, ROOT
from monitor_office2pdf_upstream_release_selection import candidate_manifest
from monitor_office2pdf_upstream_release_selection import decide
from monitor_office2pdf_upstream_release_selection import exact_office2pdf
from monitor_office2pdf_upstream_network_monitor import monitor
from monitor_office2pdf_upstream_release_selection import rejected_after_failure
from monitor_office2pdf_upstream_release_selection import rejected_record_from_path
from monitor_office2pdf_upstream_release_selection import unavailable


def self_test() -> None:
    lock = {"version": "0.7.0", "source": REGISTRY, "checksum": "a" * 64}
    current = {"versions": [{"num": "0.7.0", "yanked": False}]}
    matching = {"tag_name": "v0.7.0", "draft": False, "prerelease": False, "html_url": "https://example.test/v0.7.0"}
    assert decide("0.7.0", lock, current, matching)["status"] == "current"
    eligible = {"versions": [{"num": "0.7.1", "yanked": False}, {"num": "0.7.0", "yanked": False}]}
    assert decide("0.7.0", lock, eligible, {**matching, "tag_name": "v0.7.1"})["status"] == "eligible"
    yanked = {"versions": [{"num": "0.7.1", "yanked": True}, {"num": "0.7.0", "yanked": False}]}
    assert decide("0.7.0", lock, yanked, matching)["status"] == "current"
    major = {"versions": [{"num": "1.0.0", "yanked": False}]}
    assert decide("0.7.0", lock, major, {**matching, "tag_name": "v1.0.0"})["status"] == "deferred"
    assert decide("0.7.0", lock, eligible, matching)["status"] == "deferred"
    assert unavailable("0.7.0", lock, OSError("offline"))["status"] == "unavailable"
    for prior_status in ("current", "prepared", "eligible"):
        prior = {"status": prior_status, "candidate": {"version": "0.7.1"}, "upstream": {"release_tag": "v0.7.1"}}
        rejected = rejected_after_failure(prior, "quality-gates")
        assert rejected["status"] == "rejected"
        assert rejected["failed_stage"] == "quality-gates"
        assert rejected["candidate"] == prior["candidate"]
        assert rejected["upstream"] == prior["upstream"]
        assert "candidate quality-gates failed" in rejected["reasons"]
    with tempfile.TemporaryDirectory() as directory:
        record = Path(directory) / "monitor-result.json"
        record.write_text(json.dumps({"status": "prepared", "candidate": {"version": "0.7.1"}}), encoding="utf-8")
        assert rejected_record_from_path(record, "prepare")["candidate"]["version"] == "0.7.1"
        record.unlink()
        assert rejected_record_from_path(record, "setup")["status"] == "rejected"
    manifest = '[workspace]\n[workspace.dependencies]\noffice2pdf = { package = "office2pdf", version = "=0.7.0" }\n'
    assert exact_office2pdf(manifest) == "0.7.0"
    assert 'version = "=0.7.1"' in candidate_manifest(manifest, "0.7.1")
    try:
        exact_office2pdf('[workspace]\n[workspace.dependencies]\noffice2pdf = { version = "=0.7.0", git = "https://example.test" }\n')
    except ValueError:
        pass
    else:
        raise AssertionError("git override must be rejected")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--output", type=Path, required=False)
    parser.add_argument("--github-output", type=Path, required=False)
    parser.add_argument("--prepare-candidate", type=str, required=False)
    parser.add_argument("--reject-stage", type=str, required=False)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        self_test()
        print("office2pdf monitor self-test passed")
        return 0
    if args.reject_stage:
        if args.output is None:
            parser.error("--reject-stage requires --output")
        result = rejected_record_from_path(args.output, args.reject_stage)
    elif args.prepare_candidate:
        try:
            manifest_path = ROOT / "Cargo.toml"
            manifest_path.write_text(candidate_manifest(manifest_path.read_text(encoding="utf-8"), args.prepare_candidate), encoding="utf-8")
            result = {"schema_version": 1, "dependency": "office2pdf", "status": "prepared", "candidate": {"version": args.prepare_candidate}}
        except (KeyError, ValueError, tomllib.TOMLDecodeError) as error:
            result = {"schema_version": 1, "dependency": "office2pdf", "status": "rejected", "reasons": [str(error)]}
    else:
        try:
            result = monitor(ROOT)
        except (KeyError, ValueError, tomllib.TOMLDecodeError) as error:
            result = {"schema_version": 1, "dependency": "office2pdf", "status": "rejected", "reasons": [str(error)]}
    rendered = json.dumps(result, indent=2, sort_keys=True) + "\n"
    if args.output:
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(rendered, encoding="utf-8")
    else:
        print(rendered, end="")
    if args.github_output:
        candidate = result.get("candidate", {})
        args.github_output.write_text(f"status={result['status']}\ncandidate_version={candidate.get('version', '')}\n", encoding="utf-8")
    return 0 if args.reject_stage or result["status"] in {"current", "eligible", "deferred", "prepared"} else 1
