"""Shared constants for the KDV release contract."""
from __future__ import annotations
import re
from toml_compat import loads as toml_loads


VERSION_RE = re.compile(r"^v(?P<major>0|[1-9][0-9]*)\.(?P<minor>0|[1-9][0-9]*)\.(?P<patch>0|[1-9][0-9]*)$")
REGISTRY_SOURCE = "registry+https://github.com/rust-lang/crates.io-index"
RELEASE_CONTRACT = "multi-format-viewer"
KRR_MIN_VERSION = (0, 4, 28)
# Cargoの裸のバージョン指定はcaret互換のため、KRRを完全固定しない。
KRR_DECLARED_VERSION = ".".join(map(str, KRR_MIN_VERSION))
KRR_VERSION_REQUIREMENT = f"^{KRR_DECLARED_VERSION}"
KRR_LOCK_VERSION_RE = re.compile(r"^(?P<major>[0-9]+)\.(?P<minor>[0-9]+)\.(?P<patch>[0-9]+)$")
ADAPTER_SOURCES = (
    "crates/katana-document-viewer/src/browser_session.rs",
    "crates/katana-document-viewer/src/browser_session_command_coalescing.rs",
    "crates/katana-document-viewer/src/browser_session_command_queue.rs",
    "crates/katana-document-viewer/src/browser_session_state.rs",
    "crates/katana-document-viewer/src/browser_session_types.rs",
    "crates/katana-document-viewer/src/browser_session_worker.rs",
    "crates/katana-document-viewer/src/browser_session_worker_startup.rs",
)
FORBIDDEN_ADAPTER_MARKERS = (
    "html5ever",
    "markup5ever",
    "cssparser",
    "v8::",
    "HtmlParser",
    "HtmlRenderer",
    "HtmlBrowserProcess",
    "headless_chrome",
    "Chromium",
    "WebView",
    "KRR_CHROME_BIN",
)
FIXED_SELECTED_ENGINES = {
    "hayro": ("hayro", "0.10.0"),
    "ironcalc": ("ironcalc", "0.9.1"),
}
FIXED_ENGINE_TRANSITIVES = {"ironcalc_base": "0.9.1"}
LINUX_SANDBOX_DEPENDENCIES = {
    "libc": "0.2.192",
    "seccompiler": "0.5.0",
    "skarn-sandbox": "1.0.1",
}
KUC_VERSION = "0.9.0"
KUC_DECLARED_VERSION = f"={KUC_VERSION}"
MULTI_FORMAT_SOURCES = (
    "crates/katana-document-viewer/src/multi_format/artifact.rs",
    "crates/katana-document-viewer/src/multi_format/capability.rs",
    "crates/katana-document-viewer/src/multi_format/diagnostic.rs",
    "crates/katana-document-viewer/src/multi_format/office_preflight.rs",
    "crates/katana-document-viewer/src/multi_format/office_static_adapter.rs",
    "crates/katana-document-viewer/src/multi_format/office_worker_constraints.rs",
    "crates/katana-document-viewer/src/multi_format/office_worker_entrypoint.rs",
    "crates/katana-document-viewer/src/multi_format/office_worker_fonts.rs",
    "crates/katana-document-viewer/src/multi_format/office_worker_network_seccomp.rs",
    "crates/katana-document-viewer/src/multi_format/pdf_adapter.rs",
    "crates/katana-document-viewer/src/multi_format/spreadsheet_engine.rs",
    "crates/katana-document-viewer/src/multi_format/spreadsheet_worker_entrypoint.rs",
    "crates/katana-document-viewer/src/multi_format/spreadsheet_worker_parent.rs",
    "crates/katana-document-viewer/src/multi_format/spreadsheet_worker_spawn_windows.rs",
    "crates/katana-document-viewer/src/multi_format/spreadsheet_worker_spawn_windows_stderr.rs",
    "crates/katana-document-viewer/src/multi_format/windows_worker_executable.rs",
    "crates/katana-document-viewer/src/document_surface/mod.rs",
    "crates/katana-document-viewer/src/document_surface/frame.rs",
    "crates/katana-document-viewer/src/document_surface/page_surface.rs",
    "crates/katana-document-viewer/src/document_surface/spreadsheet_grid.rs",
)
MULTI_FORMAT_TESTS = (
    "crates/katana-document-viewer/tests/multi_format_office_preflight_contract.rs",
    "crates/katana-document-viewer/tests/multi_format_office_worker_contract.rs",
    "crates/katana-document-viewer/tests/multi_format_pdf_contract.rs",
    "crates/katana-document-viewer/tests/multi_format_source_contract.rs",
    "crates/katana-document-viewer/tests/multi_format_xlsx_contract.rs",
    "crates/katana-document-viewer/tests/xlsx_contract/fixtures.rs",
    "crates/katana-document-viewer/tests/xlsx_contract/invalid_packages.rs",
    "crates/katana-document-viewer/tests/xlsx_contract/materialization.rs",
    "crates/katana-document-viewer/tests/persistent_cache_io_contract.rs",
)
FORBIDDEN_ENGINE_PACKAGES = {
    "chromiumoxide",
    "headless_chrome",
    "pdfium-render",
    "web-view",
    "wry",
}
OFFICE_FONT_SOURCE_COMMIT = "2d85e20401920891efb7cd6272d6339685df2820"
OFFICE_FONT_HASHES = {
    "Carlito-Bold.ttf": "bb5d20f79b82599ec72983597437373a80f2d2085fa91fc144fd74e876a594db",
    "Carlito-BoldItalic.ttf": "b32928186c119599e03ca6a1ffc680fdcb7fac95772f4b95d989cf6cd3861517",
    "Carlito-Italic.ttf": "0b019225e58d702bfedcbd35c21696769f8ee115cb6343f84c2f240312450d1c",
    "Carlito-Regular.ttf": "f6418f708baede9789daef5d458c0f53d2a888af9820e8062934e504fedc6595",
    "NotoSansJP-VariableFont_wght.ttf": "c2f3b4d463500a2ddcd3849cded1fceeb9fd6d1c32e6cbecd568453ba50fc68f",
}
