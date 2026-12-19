"""Acceptance document parsing and checklist validation helpers."""
from __future__ import annotations

try:
    from scripts.release.dod_artifact_manifest import required_acceptance_file_paths
    from scripts.release.dod_config_acceptance import *
    from scripts.release.dod_config_core import *
except ModuleNotFoundError:
    from dod_artifact_manifest import required_acceptance_file_paths
    from dod_config_acceptance import *
    from dod_config_core import *

def _section_text(markdown: str, heading: str) -> str:
    lines = markdown.splitlines()
    try:
        start = next(index + 1 for index, line in enumerate(lines) if line.strip() == heading)
    except StopIteration:
        return ""
    end = next((index for index in range(start, len(lines)) if lines[index].startswith("## ")), len(lines))
    return "\n".join(lines[start:end])

def acceptance_evidence(acceptance: str) -> dict[str, str]:
    evidence: dict[str, str] = {}
    for line in acceptance.splitlines():
        match = EVIDENCE_FIELD_RE.match(line)
        if match:
            evidence[match.group("field")] = match.group("value")
    return evidence


def human_acceptance_note_errors(acceptance: str) -> list[str]:
    evidence_section = _section_text(acceptance, "## Evidence")
    notes = [
        match.group("note").strip()
        for line in evidence_section.splitlines()
        if (match := HUMAN_ACCEPTANCE_NOTE_RE.match(line))
    ]
    if not notes:
        return [
            "acceptance evidence missing human acceptance note; add "
            "`- human acceptance: ...` describing the real-machine `just storybook` check."
        ]
    valid_notes = [
        note
        for note in notes
        if human_acceptance_note_is_valid(note)
    ]
    if valid_notes:
        return []
    return [
        "acceptance evidence human acceptance note must mention "
        "`just storybook`, `KatanA`, and `interactive`, and must not be an automated/headless-only note."
    ]


def human_acceptance_note_is_valid(note: str) -> bool:
    lowered = note.lower()
    return all(
        token.lower() in lowered for token in HUMAN_ACCEPTANCE_NOTE_REQUIRED_TOKENS
    ) and not any(marker.lower() in lowered for marker in HUMAN_ACCEPTANCE_NOTE_FORBIDDEN_MARKERS)


def acceptance_checklist_items(acceptance: str) -> list[tuple[str, str]]:
    checklist = _section_text(acceptance, "## Acceptance Checklist")
    return [
        (match.group("status"), match.group("label"))
        for match in CHECKLIST_ITEM_RE.finditer(checklist)
    ]


def missing_acceptance_checks(checklist_items: list[tuple[str, str]]) -> list[str]:
    labels = [label for _, label in checklist_items]
    return [
        required
        for required in REQUIRED_ACCEPTANCE_CHECKS
        if not any(label_starts_with_required_check(label, required) for label in labels)
    ]


def label_starts_with_required_check(label: str, required: str) -> bool:
    normalized_label = label.strip().lower().strip("`")
    normalized_required = required.strip().lower().strip("`")
    return normalized_label.startswith(normalized_required)


def missing_acceptance_matrix_rows(acceptance: str) -> list[str]:
    item_cells = acceptance_matrix_item_cells(acceptance)
    return [
        required
        for required in REQUIRED_ACCEPTANCE_CHECKS
        if not any(required.lower() in item for item in item_cells)
    ]


def weak_acceptance_matrix_evidence_rows(acceptance: str) -> list[str]:
    rows = acceptance_matrix_rows_by_item(acceptance)
    weak_rows: list[str] = []
    for required, required_tokens in REQUIRED_ACCEPTANCE_MATRIX_EVIDENCE_TOKENS:
        row = next(
            (
                cells
                for item, cells in rows.items()
                if label_starts_with_required_check(item, required)
            ),
            None,
        )
        if row is None or len(row) < 2:
            continue
        evidence = row[1].lower()
        missing_tokens = [
            token for token in required_tokens if token.lower() not in evidence
        ]
        if missing_tokens:
            weak_rows.append(f"{required} missing {', '.join(missing_tokens)}")
    return weak_rows


def acceptance_matrix_rows_by_item(acceptance: str) -> dict[str, list[str]]:
    matrix = _section_text(acceptance, REQUIRED_MATRIX_HEADING)
    rows: dict[str, list[str]] = {}
    for line in matrix.splitlines():
        cells = acceptance_matrix_cells(line)
        if cells:
            rows[cells[0]] = cells
    return rows


def acceptance_matrix_item_cells(acceptance: str) -> list[str]:
    matrix = _section_text(acceptance, REQUIRED_MATRIX_HEADING)
    return [
        cells[0]
        for line in matrix.splitlines()
        if (cells := acceptance_matrix_cells(line))
    ]


def pending_acceptance_matrix_rows(acceptance: str) -> list[str]:
    matrix = _section_text(acceptance, REQUIRED_MATRIX_HEADING)
    pending_rows: list[str] = []
    for line in matrix.splitlines():
        cells = acceptance_matrix_cells(line)
        if len(cells) >= 3 and "pending" in cells[2]:
            pending_rows.append(cells[0])
    return pending_rows


def weak_acceptance_matrix_rows(acceptance: str) -> list[str]:
    matrix = _section_text(acceptance, REQUIRED_MATRIX_HEADING)
    weak_rows: list[str] = []
    for line in matrix.splitlines():
        cells = acceptance_matrix_cells(line)
        if len(cells) >= 3 and not (
            "accepted" in cells[2] or "confirmed" in cells[2]
        ):
            weak_rows.append(cells[0])
    return weak_rows


def acceptance_matrix_cells(line: str) -> list[str]:
    if not line.startswith("|") or line.startswith("| ---"):
        return []
    cells = [cell.strip().lower() for cell in line.strip("|").split("|")]
    if cells and cells[0] == "acceptance item":
        return []
    return cells


def missing_acceptance_artifacts(acceptance: str) -> list[str]:
    return [
        required
        for required in REQUIRED_ACCEPTANCE_ARTIFACTS
        if required not in acceptance
    ]


def missing_acceptance_artifact_files() -> list[str]:
    return [
        str(path.relative_to(ROOT))
        for path in required_acceptance_file_paths()
        if not path.is_file() or path.stat().st_size == 0
    ]
