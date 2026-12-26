from __future__ import annotations
import argparse
import json
from pathlib import Path
from measure_office_fidelity_common import DEFAULT_REFERENCE
from measure_office_fidelity_xml_geometry import cell_coordinate
from measure_office_fidelity_xml_geometry import cell_range
from measure_office_fidelity_source_contract import load_reference
from measure_office_fidelity_record_measurement import measure
from measure_office_fidelity_xml_geometry import normalize_color
from measure_office_fidelity_xlsx_source_analysis import normalized_track_delta
from measure_office_fidelity_xlsx_source_analysis import source_font_difference
from measure_office_fidelity_record_measurement import tolerance_failures
from measure_office_fidelity_record_measurement import verify_record


def self_test() -> None:
    assert cell_coordinate("A1") == (0, 0)
    assert cell_coordinate("AA10") == (9, 26)
    assert cell_range("B2:D4") == (1, 1, 3, 3)
    assert normalize_color("00ffffff") == "FFFFFF"
    assert normalize_color("#183B66") == "183B66"
    assert normalize_color("theme:1") is None
    assert normalized_track_delta([1.0, 3.0], [10, 30]) == 0.0
    assert normalized_track_delta([1.0, 3.0], [10, None]) is None
    assert source_font_difference(
        {"name": None, "size_px": 11.0, "bold": True, "italic": False, "color": "FFFFFF"},
        {"family": "Inter", "size_px": 11, "bold": True, "italic": False, "text_color": "#FFFFFF"},
    ) is False


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--reference", type=Path, default=DEFAULT_REFERENCE)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--verify", action="store_true")
    parser.add_argument("--verify-record", type=Path)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test:
        self_test()
        return
    if args.verify_record is not None:
        verify_record(args.reference, args.verify_record)
        return
    if args.output is None:
        raise SystemExit("--output is required unless --self-test or --verify-record is used")
    if args.output.exists():
        raise SystemExit(f"refusing to overwrite existing fidelity record: {args.output}")
    result = measure(args.reference)
    failures = tolerance_failures(load_reference(args.reference), result) if args.verify else []
    result["verification"] = {
        "tolerances_checked": args.verify,
        "tolerances_met": not failures,
        "failures": failures,
    }
    if failures:
        raise SystemExit("fidelity measurement exceeds tolerance:\n" + "\n".join(failures))
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with args.output.open("x", encoding="utf-8") as output:
        json.dump(result, output, ensure_ascii=False, indent=2)
        output.write("\n")
