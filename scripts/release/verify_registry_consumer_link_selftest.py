"""Self-test fixtures for the registry-consumer verifier."""
from __future__ import annotations

from pathlib import Path
import tempfile

if __package__:
    from .verify_registry_consumer_link_checks import (
        EXPECTED_KRR_VERSION, EXPECTED_OFFICE_PACKAGES, REGISTRY_SOURCE, locked_registry_version,
        manifest_errors, office_conversion_marker_errors, package_errors, runtime_graph_errors,
    )
else:
    from verify_registry_consumer_link_checks import (
        EXPECTED_KRR_VERSION, EXPECTED_OFFICE_PACKAGES, REGISTRY_SOURCE, locked_registry_version,
        manifest_errors, office_conversion_marker_errors, package_errors, runtime_graph_errors,
    )


def registry_metadata() -> dict[str, object]:
    root_id = "kdv-v8-registry-consumer 0.1.0 (path+file:///consumer)"
    return {"packages": [
        {"id": root_id, "name": "kdv-v8-registry-consumer", "version": "0.1.0", "source": None},
        {"id": "katana-document-viewer 0.5.6 (registry)", "name": "katana-document-viewer", "version": "0.5.6", "source": REGISTRY_SOURCE},
        {"id": f"katana-render-runtime {EXPECTED_KRR_VERSION} (registry)", "name": "katana-render-runtime", "version": EXPECTED_KRR_VERSION, "source": REGISTRY_SOURCE},
        *[{"name": name, "version": version, "source": REGISTRY_SOURCE} for name, version in EXPECTED_OFFICE_PACKAGES.items()],
        {"name": "zip", "version": "9.1.2", "source": REGISTRY_SOURCE},
    ], "resolve": {"root": root_id, "nodes": [{
        "id": "katana-document-viewer 0.5.6 (registry)",
        "deps": [{"pkg": f"katana-render-runtime {EXPECTED_KRR_VERSION} (registry)",
                  "dep_kinds": [{"kind": None}]}],
    }]}}


def check_runtime_graph() -> None:
    metadata = registry_metadata()
    # manifest_path も描画エンジン内部のファイルも不要。
    assert not runtime_graph_errors(metadata)
    metadata["packages"].append({"name": "unrelated", "source": REGISTRY_SOURCE})
    assert not runtime_graph_errors(metadata)
    for field, value in [("version", "0.0.0"), ("source", None), ("id", "unrelated")]:
        changed = registry_metadata()
        changed["packages"][2][field] = value
        assert runtime_graph_errors(changed)
    for kind in ("dev", "build", "missing"):
        changed = registry_metadata()
        edge = {} if kind == "missing" else {"kind": kind}
        changed["resolve"]["nodes"][0]["deps"][0]["dep_kinds"] = [edge]
        assert runtime_graph_errors(changed)
    changed = registry_metadata()
    changed["packages"].append(metadata["packages"][2])
    assert runtime_graph_errors(changed)
    check_v8_dependency_boundary()
    metadata["resolve"]["nodes"] = []
    assert runtime_graph_errors(metadata)


def check_v8_dependency_boundary() -> None:
    metadata = registry_metadata()
    v8 = {"id": "v8 150 (registry)", "name": "v8", "version": "150.0.0",
          "source": REGISTRY_SOURCE}
    metadata["packages"].append(v8)
    edge = {"pkg": v8["id"], "dep_kinds": [{"kind": None}]}
    metadata["resolve"]["nodes"].append({"id": metadata["packages"][2]["id"], "deps": [edge]})
    assert not runtime_graph_errors(metadata)
    assert not package_errors(metadata, "0.5.6")
    metadata["resolve"]["nodes"][0]["deps"].append(edge)
    assert runtime_graph_errors(metadata) == ["KDV must not depend directly on V8."]
    assert "KDV must not depend directly on V8." in package_errors(metadata, "0.5.6")


def self_test(prepare_consumer) -> None:
    with tempfile.TemporaryDirectory(prefix="kdv-consumer-lock-test-") as directory:
        lock_path = Path(directory) / "Cargo.lock"
        lock_path.write_text(f'[[package]]\nname = "example"\nversion = "1.2.3"\nsource = "{REGISTRY_SOURCE}"\n', encoding="utf-8")
        assert locked_registry_version("example", lock_path) == "1.2.3"
        lock_path.write_text(lock_path.read_text(encoding="utf-8").replace("1.2.3", "1.2.4"), encoding="utf-8")
        assert locked_registry_version("example", lock_path) == "1.2.4"
        try:
            locked_registry_version("missing", lock_path)
        except ValueError:
            pass
        else:
            raise AssertionError("missing registry package must fail closed")
    with tempfile.TemporaryDirectory(prefix="kdv-v8-registry-consumer-self-test-") as directory:
        manifest_path = prepare_consumer(Path(directory), "0.5.6") / "Cargo.toml"
        assert not manifest_errors(manifest_path, "0.5.6")
    metadata = registry_metadata()
    assert package_errors(metadata, "0.5.6") == []
    check_runtime_graph()
    legacy_zip = registry_metadata(); legacy_zip["packages"].append({"name": "zip", "version": "2.5.0", "source": REGISTRY_SOURCE})
    assert "fresh consumer must use ZIP 9 without legacy ZIP versions." in package_errors(legacy_zip, "0.5.6")
    legacy_fork = registry_metadata(); legacy_fork["packages"].append({"name": "office2pdf-docx-rs", "version": "0.1.0", "source": REGISTRY_SOURCE})
    assert "fresh consumer must not retain another office2pdf-docx-rs version." in package_errors(legacy_fork, "0.5.6")
    missing_office = registry_metadata(); missing_office["packages"] = [p for p in missing_office["packages"] if p["name"] != "office2pdf"]
    assert f"fresh consumer must resolve exactly office2pdf {EXPECTED_OFFICE_PACKAGES['office2pdf']}." in package_errors(missing_office, "0.5.6")
    published_krr = registry_metadata(); published_krr["packages"][2]["version"] = EXPECTED_KRR_VERSION; assert package_errors(published_krr, "0.5.6") == []
    previous_krr = registry_metadata()
    previous_krr["packages"][2]["version"] = "0.0.0"
    assert f"expected registry katana-render-runtime {EXPECTED_KRR_VERSION}." in package_errors(previous_krr, "0.5.6")
    metadata["packages"].append({"name": "v8", "version": "152.2.0", "source": "git+https://example.invalid/v8"})
    assert package_errors(metadata, "0.5.6") == [
        "fresh consumer resolved a non-registry dependency: 'v8' from 'git+https://example.invalid/v8'.",
    ]
    missing_viewer = registry_metadata(); missing_viewer["packages"] = [p for p in missing_viewer["packages"] if p["name"] != "katana-document-viewer"]
    assert "fresh consumer did not resolve exactly one published KDV package." in package_errors(missing_viewer, "0.5.6")
    path_krr = registry_metadata(); path_krr["packages"][2]["source"] = None
    assert "fresh consumer resolved a non-registry dependency: 'katana-render-runtime' from None." in package_errors(path_krr, "0.5.6")
    marker = "stage=office.conversion "; assert office_conversion_marker_errors(marker, "cold") == []; assert office_conversion_marker_errors("", "restart") == []
    assert office_conversion_marker_errors("", "cold"); assert office_conversion_marker_errors(marker, "restart")
