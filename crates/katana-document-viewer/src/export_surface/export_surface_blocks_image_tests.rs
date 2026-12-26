use super::SurfaceImageBlock;

#[test]
fn missing_svg_path_returns_none() -> std::io::Result<()> {
    let root = tempfile::tempdir()?;
    let path = root.path().join("missing.svg");
    assert!(SurfaceImageBlock::from_path(&path, None, "missing".to_string()).is_none());
    Ok(())
}
