"""Source-level release contract checks."""
from __future__ import annotations
import hashlib
from pathlib import Path
from release_contract_config import *


def office_test_source(root: Path, entry: str, module: str, relative: str) -> str:
    tests = root / "crates/katana-document-viewer/tests"
    source = (tests / entry).read_text(encoding="utf-8")
    declaration = f'#[path = "{relative}"]\nmod {module};'
    if declaration not in source:
        raise ValueError(f"{entry} must declare {module} from {relative}")
    return source + "\n" + (tests / relative).read_text(encoding="utf-8")


def office_baseline_source(root: Path) -> str:
    return office_test_source(
        root, "office_wrapped_title_contract.rs", "probe", "support/office_wrapped_title_probe.rs"
    )


def multi_format_source_errors(root: Path) -> list[str]:
    errors: list[str] = []
    for relative in (*MULTI_FORMAT_SOURCES, *MULTI_FORMAT_TESTS):
        if not (root / relative).is_file():
            errors.append(f"multi-format release source is missing: {relative}.")
    production = "\n".join(
        (root / relative).read_text(encoding="utf-8")
        for relative in MULTI_FORMAT_SOURCES
        if (root / relative).is_file()
    )
    for marker in ("Chromium", "WebView", "PDFium", "headless_chrome", "pdfium_render"):
        if marker in production:
            errors.append(f"multi-format production source must not own forbidden engine {marker}.")
    required = (
        "OfficePackagePreflight",
        "OfficeWorkerEntrypoint",
        "PdfViewerSession",
        "SpreadsheetViewerSession",
        "SpreadsheetWorkerEntrypoint",
        "SeccompFilter",
        "NetPolicy::Deny",
        "GenericGrid",
        "ImageSurface",
        "DocumentSurfaceFrame",
        "DocumentPageSurfaceFrame",
        "DocumentGridSurfaceFrame",
        "SpreadsheetGridSurface",
    )
    missing = [token for token in required if token not in production]
    if missing:
        errors.append("multi-format implementation is incomplete: " + ", ".join(missing) + ".")
    public_surface = (root / "crates/katana-document-viewer/src/lib.rs").read_text(
        encoding="utf-8"
    )
    if "katana_ui_core" in public_surface or "katana-document-viewer-kuc" in public_surface:
        errors.append("KDV public API must not expose KUC types or the forbidden cross-layer crate.")
    if "egui" in production:
        errors.append("KDV multi-format production source must remain egui-independent.")
    return errors


def office_font_contract_errors(root: Path) -> list[str]:
    font_root = root / "crates/katana-document-viewer/assets/fonts"
    font_workflow_path = "crates/katana-document-viewer/assets/fonts/**"
    errors: list[str] = []
    for name, expected in OFFICE_FONT_HASHES.items():
        path = font_root / name
        if not path.is_file():
            errors.append(f"deterministic Office font is missing: {name}.")
            continue
        actual = hashlib.sha256(path.read_bytes()).hexdigest()
        if actual != expected:
            errors.append(f"deterministic Office font checksum changed: {name}.")
    source = font_root / "SOURCE.md"
    source_text = source.read_text(encoding="utf-8") if source.is_file() else ""
    if OFFICE_FONT_SOURCE_COMMIT not in source_text:
        errors.append("Office font source commit is missing from SOURCE.md.")
    license_path = font_root / "OFL.txt"
    license_text = license_path.read_text(encoding="utf-8") if license_path.is_file() else ""
    if "SIL OPEN FONT LICENSE Version 1.1" not in license_text:
        errors.append("Office fallback font OFL 1.1 license is missing.")
    for workflow_name in ("test-and-build.yml", "release-preflight.yml"):
        workflow_path = root / ".github/workflows" / workflow_name
        workflow_text = (
            workflow_path.read_text(encoding="utf-8") if workflow_path.is_file() else ""
        )
        if font_workflow_path not in workflow_text:
            errors.append(
                f"{workflow_name} must run when deterministic Office fonts change."
            )
    try:
        contract = office_test_source(
            root, "multi_format_office_worker_contract.rs", "raster_checks",
            "multi_format_office_worker/raster_checks.rs",
        )
        baseline = office_baseline_source(root)
    except (OSError, ValueError) as error:
        return [*errors, f"Office test source is incomplete: {error}"]
    for token in (
        "paragraph_row_bands",
        "PPTX text lines must not overlap",
        "each Japanese glyph must render as ink instead of tofu",
        "Japanese glyphs must not collapse to repeated tofu boxes",
    ):
        if token not in contract:
            errors.append(f"Office cross-platform pixel contract is missing: {token}.")
    errors.extend(office_baseline_contract_errors(baseline))
    return errors


def office_baseline_contract_errors(source: str) -> list[str]:
    required = (
        "representative_pptx_preserves_21_6pt_paragraph_baseline_advance",
        "paragraph_spacing_gate_rejects_compressed_actual_worker_pdf",
        "baseline_y_pt: transform.m32",
        "pdf_extract::output_doc_page",
        "all four paragraphs must remain complete in the actual worker PDF",
        "baselines.len() == 4",
        "(19.0..=24.0).contains(&(pair[0] - pair[1]))",
        "pdf.change_page_content(page_id, content.encode()?)?",
        "!preserves_paragraph_spacing(&baselines)",
    )
    errors = [f"Office PDF baseline contract is missing: {token}." for token in required if token not in source]
    if re.search(r"assert!\(\s*preserves_paragraph_spacing\(&baselines\)", source) is None:
        errors.append("Office PDF baseline contract must assert the actual paragraph spacing.")
    return errors


def cargo_config_errors(config: Path) -> list[str]:
    if not config.exists():
        return []
    text = config.read_text(encoding="utf-8")
    if "katana-render-runtime" in text and "path" in text:
        return ["KDV release must not use a local katana-render-runtime path overlay."]
    return []


def adapter_source_errors(root: Path) -> list[str]:
    errors: list[str] = []
    for relative in ADAPTER_SOURCES:
        path = root / relative
        if not path.is_file():
            errors.append(f"browser-session adapter source is missing: {relative}.")
            continue
        source = path.read_text(encoding="utf-8")
        for marker in FORBIDDEN_ADAPTER_MARKERS:
            if marker in source:
                errors.append(f"browser-session adapter must not own {marker}: {relative}.")
    return errors


def integration_contract_errors(root: Path) -> list[str]:
    path = root / "crates/katana-document-viewer/tests/browser_session_adapter_contract.rs"
    if not path.is_file():
        return ["browser-session adapter integration contract is missing."]
    source = path.read_text(encoding="utf-8")
    required = (
        "public_adapter_forwards_in_process_runtime_commands",
        "adapter_boundary_does_not_reintroduce_html_semantics_or_an_external_browser",
        "burst_continuous_input_preserves_discrete_input_and_frame_progress",
        "HtmlBrowserSource::new",
        "adapter.navigate",
        "adapter.refresh_frame",
        "adapter.close",
    )
    missing = [token for token in required if token not in source]
    if not missing:
        return []
    return ["browser-session adapter integration contract is incomplete: " + ", ".join(missing) + "."]
