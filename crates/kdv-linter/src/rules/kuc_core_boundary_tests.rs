use super::KucCoreBoundaryRule;
use crate::diagnostics::KdvLintError;
use crate::rules::test_helpers::FixtureWorkspace;
use crate::workspace::PortablePath;

#[test]
fn kuc_core_boundary_rejects_direct_module_path() -> Result<(), KdvLintError> {
    let fixture = FixtureWorkspace::new().with_default_manifests()?;
    fixture.write_rust_file(
        "crates/katana-document-viewer/src/viewer/media_action.rs",
        r#"
#[path = "../../../katana-ui-core/src/render_model/host_action_media.rs"]
mod host_action_media;
"#,
    )?;

    let violations = KucCoreBoundaryRule::check(&fixture.workspace()?)?;

    assert!(violations.iter().any(|violation| {
        violation.rule == "kuc-source-boundary"
            && PortablePath::new(&violation.file).contains("katana-document-viewer/src")
    }));
    Ok(())
}

#[test]
fn kuc_core_boundary_rejects_include_str() -> Result<(), KdvLintError> {
    let fixture = FixtureWorkspace::new().with_default_manifests()?;
    fixture.write_rust_file(
        "crates/katana-document-viewer/src/viewer/source.rs",
        r#"
const SOURCE: &str = include_str!("../../../katana-ui-core/src/lib.rs");
"#,
    )?;

    let violations = KucCoreBoundaryRule::check(&fixture.workspace()?)?;

    assert!(violations.iter().any(|violation| {
        violation.rule == "kuc-source-boundary"
            && PortablePath::new(&violation.file).contains("katana-document-viewer/src")
    }));
    Ok(())
}

#[test]
fn kuc_core_boundary_ignores_comments_and_unrelated_names() -> Result<(), KdvLintError> {
    let fixture = FixtureWorkspace::new().with_default_manifests()?;
    fixture.write_rust_file(
        "crates/katana-document-viewer/src/viewer/media_action.rs",
        r#"
// include!("../../katana-ui-core/src/lib.rs");
const LOCAL: &str = include_str!("katana-ui-core-notes.md");
"#,
    )?;

    let violations = KucCoreBoundaryRule::check(&fixture.workspace()?)?;

    assert!(violations.is_empty());
    Ok(())
}

#[test]
fn kuc_core_boundary_allows_public_file_tree_api() -> Result<(), KdvLintError> {
    let fixture = FixtureWorkspace::new().with_default_manifests()?;
    fixture.write_rust_file(
        "crates/katana-document-viewer/src/sidebar.rs",
        r#"
use katana_ui_core::molecule::FileTree;

pub fn render(tree: FileTree) { let _ = tree; }
"#,
    )?;

    let violations = KucCoreBoundaryRule::check(&fixture.workspace()?)?;

    assert!(violations.is_empty());
    Ok(())
}

#[test]
fn kuc_core_boundary_ignores_kuc_source_files() -> Result<(), KdvLintError> {
    let fixture = FixtureWorkspace::new().with_default_manifests()?;
    fixture.write_rust_file(
        "crates/katana-ui-core/src/molecule/file_tree.rs",
        "#[path = \"other.rs\"] mod other;",
    )?;
    assert!(KucCoreBoundaryRule::check(&fixture.workspace()?)?.is_empty());
    Ok(())
}

#[test]
fn kuc_core_boundary_rejects_multiline_storybook_imports() -> Result<(), KdvLintError> {
    let fixture = FixtureWorkspace::new().with_default_manifests()?;
    fixture.write_rust_file(
        "tools/kdv-storybook/src/consumer.rs",
        r#"
const SOURCE: &[u8] = include_bytes!(
    concat!(env!("CARGO_MANIFEST_DIR"), "/../../katana-ui-core/src/lib.rs")
);
include!(r"registry\katana-ui-core-0.8.5\src\lib.rs");
"#,
    )?;
    let violations = KucCoreBoundaryRule::check(&fixture.workspace()?)?;
    assert_eq!(violations.len(), 2);
    Ok(())
}
