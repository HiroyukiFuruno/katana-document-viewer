use crate::KucDiagramControlResolver;
use crate::catalog::StorybookFixture;
use crate::preview::{PreviewBuilder, PreviewScene};
use katana_document_viewer::{ViewerInteractionConfig, ViewerViewport};
use katana_ui_core::render_model::{UiNode, UiNodeKind};
use katana_ui_core_storybook::{UiTreeRenderArea, UiTreeSurfaceHost};
use std::path::PathBuf;

const VIEWPORT_HEIGHT: f32 = 6_000.0;
const BASIC_ROLES: &[&str] = &["heading", "code", "list-marker", "list-item"];
const BASIC_STYLES: &[&str] = &[
    "kdv-task-empty",
    "kdv-task-done",
    "kdv-task-progress",
    "kdv-task-blocked",
];
const DIAGRAM_HOST_ACTIONS: &[&str] = &["fullscreen"];
const DIAGRAM_INTERNAL_ACTIONS: &[&str] =
    &["pan-up", "pan-down", "reset-view", "zoom-in", "zoom-out"];

#[test]
fn katana_markdown_fixtures_reach_kuc_feature_matrix() -> Result<(), Box<dyn std::error::Error>> {
    for case in markdown_cases() {
        let scene = MatrixSupport::build_scene(&case)?;
        MatrixSupport::assert_scene(&case, &scene);
    }
    Ok(())
}

#[test]
fn katana_markdown_bundled_js_loads_from_an_empty_runtime_directory()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir().map_err(|error| {
        std::io::Error::other(format!("cold asset temporary directory: {error}"))
    })?;
    let executable = std::env::current_exe()
        .map_err(|error| std::io::Error::other(format!("cold asset test executable: {error}")))?;
    let (first, second) = std::thread::scope(|scope| {
        let first = scope.spawn(|| run_cold_asset_matrix(&executable, directory.path()));
        let second = scope.spawn(|| run_cold_asset_matrix(&executable, directory.path()));
        (first.join(), second.join())
    });
    for result in [first, second] {
        let output =
            result.map_err(|_| std::io::Error::other("cold asset subprocess panicked"))??;
        assert!(
            output.status.success(),
            "cold asset rendering failed: stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed"),
            "cold asset subprocess did not run the expected test"
        );
    }
    Ok(())
}

fn run_cold_asset_matrix(
    executable: &std::path::Path,
    directory: &std::path::Path,
) -> std::io::Result<std::process::Output> {
    std::process::Command::new(executable)
        .args([
            "--exact",
            "preview_katana_markdown_matrix_tests::katana_markdown_fixtures_reach_kuc_feature_matrix",
            "--test-threads=1",
        ])
        .env("TMPDIR", directory)
        .env("TMP", directory)
        .env("TEMP", directory)
        .env_remove("MERMAID_JS")
        .env_remove("DRAWIO_JS")
        .env_remove("MATHJAX_JS")
        .output()
        .map_err(|error| std::io::Error::other(format!("cold asset subprocess {}: {error}", executable.display())))
}

#[derive(Clone, Copy)]
struct MatrixCase {
    fixture: &'static str,
    roles: &'static [&'static str],
    styles: &'static [&'static str],
    kinds: &'static [UiNodeKind],
    host_actions: &'static [&'static str],
    internal_diagram_actions: &'static [&'static str],
    minimum_image_surfaces: usize,
}

fn markdown_cases() -> Vec<MatrixCase> {
    vec![
        visible_basic("katana/sample.md"),
        visible_basic("katana/sample.ja.md"),
        visible_basic("katana/sample_basic.md"),
        visible_basic("katana/sample_basic.ja.md"),
        visible_diagram("katana/sample_diagrams.md"),
        visible_diagram("katana/sample_diagrams.ja.md"),
        visible_html("katana/sample_html.md"),
        visible_html("katana/sample_html.ja.md"),
    ]
}

fn visible_basic(fixture: &'static str) -> MatrixCase {
    MatrixCase {
        fixture,
        roles: BASIC_ROLES,
        styles: BASIC_STYLES,
        kinds: &[UiNodeKind::Divider],
        host_actions: &[],
        internal_diagram_actions: &[],
        minimum_image_surfaces: 0,
    }
}

fn visible_diagram(fixture: &'static str) -> MatrixCase {
    MatrixCase {
        fixture,
        roles: &["heading"],
        styles: &[],
        kinds: &[UiNodeKind::ImageSurface],
        host_actions: DIAGRAM_HOST_ACTIONS,
        internal_diagram_actions: DIAGRAM_INTERNAL_ACTIONS,
        minimum_image_surfaces: 1,
    }
}

fn visible_html(fixture: &'static str) -> MatrixCase {
    MatrixCase {
        fixture,
        roles: &["heading", "html-centered-preview"],
        styles: &[],
        kinds: &[UiNodeKind::Divider],
        host_actions: &[],
        internal_diagram_actions: &[],
        minimum_image_surfaces: 0,
    }
}

struct MatrixSupport;

#[path = "preview_katana_markdown_matrix_tests/build_tests.rs"]
mod build;

#[path = "preview_katana_markdown_matrix_tests/tree_queries_tests.rs"]
mod tree_queries;
