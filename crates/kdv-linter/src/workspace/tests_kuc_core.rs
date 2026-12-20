use super::*;

#[test]
fn load_does_not_collect_kuc_core_sources() -> Result<(), KdvLintError> {
    let root = workspace_fixture("kuc-core");
    let kuc_source = root.join("crates/katana-ui-core/src");
    std::fs::create_dir_all(&kuc_source).map_err(|source| KdvLintError::Read {
        path: kuc_source.clone(),
        source,
    })?;
    write_text(&kuc_source.join("lib.rs"), "invalid Rust {")?;

    let workspace = WorkspaceModel::load(&root)?;

    assert!(workspace.rust_files().is_empty());
    assert!(workspace.storybook_files().is_empty());
    std::fs::remove_dir_all(&root).map_err(|source| KdvLintError::Read {
        path: root.clone(),
        source,
    })?;
    Ok(())
}
