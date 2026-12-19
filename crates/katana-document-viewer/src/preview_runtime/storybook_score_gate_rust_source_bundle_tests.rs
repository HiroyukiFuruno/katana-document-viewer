use super::rust_source_bundle::RustSourceBundle;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

fn fixture_root(label: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir().join(format!("kdv-rust-source-{label}-{nonce}"));
    fs::create_dir(&root)?;
    Ok(root)
}

fn write(root: &Path, name: &str, source: &str) -> Result<(), Box<dyn std::error::Error>> {
    fs::write(root.join(name), source)?;
    Ok(())
}

#[test]
fn real_score_sources_are_recursively_bundled_in_order() -> Result<(), Box<dyn std::error::Error>> {
    let crate_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repository_root = crate_root
        .parent()
        .and_then(Path::parent)
        .ok_or("repository root")?;
    let crop = repository_root.join("tools/kdv-storybook/src/frame_score_preview_crop_tests.rs");
    let node = repository_root.join("tools/kdv-storybook/src/document_viewer/node_factory.rs");
    let crop_bundle = RustSourceBundle::resolve(&crop, repository_root)?;
    let node_bundle = RustSourceBundle::resolve(&node, repository_root)?;
    assert!(crop_bundle.files.len() > 10);
    assert!(crop_bundle.source.contains("image_controls_enabled: false"));
    assert!(node_bundle.source.contains("fn uses_media_row_wrapper"));
    Ok(())
}

#[test]
fn comments_are_ignored_but_invalid_module_forms_fail_closed()
-> Result<(), Box<dyn std::error::Error>> {
    for (label, entry, child) in [
        ("missing", "#[path = \"missing.rs\"]\nmod child;\n", None),
        (
            "duplicate",
            "#[path = \"child.rs\"]\nmod one;\n#[path = \"child.rs\"]\nmod two;\n",
            Some("fn child() {}\n"),
        ),
        ("escape", "#[path = \"../outside.rs\"]\nmod child;\n", None),
        ("dynamic", "#[path = PATH]\nmod child;\n", None),
        (
            "invalid-visibility",
            "#[path = \"child.rs\"]\npub(unknown) mod child;\n",
            None,
        ),
        ("unsupported", "mod child;\n", None),
        ("include", "include!(\"child.rs\");\n", None),
    ] {
        assert_invalid_case(label, entry, child)?;
    }
    assert_line_comments()
}

fn assert_line_comments() -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture_root("comments")?;
    write(
        &root,
        "entry.rs",
        "// /* #[path = \"missing.rs\"]\n#[path = \"child.rs\"]\nmod child;\n",
    )?;
    write(&root, "child.rs", "fn child() {}\n")?;
    assert_eq!(
        2,
        RustSourceBundle::resolve(&root.join("entry.rs"), &root)?
            .files
            .len()
    );
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn source_bundle_reports_invalid_path_and_read_inputs() -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture_root("invalid-paths")?;
    write(&root, "entry.rs", "#[path = \"child.rs\"\nmod child;\n")?;
    assert!(RustSourceBundle::resolve(&root.join("entry.rs"), &root).is_err());
    write(&root, "entry.rs", "#[path = \"\"]\nmod child;\n")?;
    assert!(RustSourceBundle::resolve(&root.join("entry.rs"), &root).is_err());
    write(&root, "entry.rs", "#[path = \"child$\"]\nmod child;\n")?;
    assert!(RustSourceBundle::resolve(&root.join("entry.rs"), &root).is_err());
    write(&root, "entry.rs", "#[path = \"child.rs\"]\nfn child() {}\n")?;
    assert!(RustSourceBundle::resolve(&root.join("entry.rs"), &root).is_err());
    write(&root, "entry.rs", "#[path = \"unused.rs\"]\n")?;
    let invalid = RustSourceBundle::resolve(&root.join("entry.rs"), &root);
    assert!(matches!(invalid, Err(e) if e.contains("unterminated path module")));
    let unreadable = RustSourceBundle::resolve(&root, &root);
    assert!(matches!(unreadable, Err(e) if e.contains("cannot read Rust source")));
    let absent = RustSourceBundle::resolve(&root, &root.join("absent"));
    assert!(matches!(absent, Err(e) if e.contains("cannot resolve repository root")));
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn source_bundle_rejects_canonical_path_outside_repository()
-> Result<(), Box<dyn std::error::Error>> {
    let root = fixture_root("outside-path")?;
    let outside = fixture_root("outside-source")?;
    let outside_file = outside.join("child.rs");
    write(&outside, "child.rs", "fn child() {}\n")?;
    write(
        &root,
        "entry.rs",
        &format!("#[path = \"{}\"]\nmod child;\n", outside_file.display()),
    )?;
    assert!(RustSourceBundle::resolve(&root.join("entry.rs"), &root).is_err());
    fs::remove_dir_all(root)?;
    fs::remove_dir_all(outside)?;
    Ok(())
}

#[test]
fn bundled_modules_respect_line_and_block_comment_boundaries()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let entry = root.join("entry.rs");
    let text = "/* open\nmod ignored;\n*/#[path = \"child.rs\"]\n/* inline */mod child; // /*\n";
    fs::write(&entry, text)?;
    write(root, "child.rs", "fn child() {}\n")?;
    assert_eq!(RustSourceBundle::resolve(&entry, root)?.files.len(), 2);
    fs::write(&entry, "/* not closed\nmod hidden;\n")?;
    let invalid = RustSourceBundle::resolve(&entry, root);
    assert!(matches!(invalid, Err(e) if e.contains("unterminated Rust block comment")));
    Ok(())
}

fn assert_invalid_case(
    label: &str,
    entry: &str,
    child: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture_root(label)?;
    write(&root, "entry.rs", entry)?;
    if let Some(source) = child {
        write(&root, "child.rs", source)?;
    }
    assert!(RustSourceBundle::resolve(&root.join("entry.rs"), &root).is_err());
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn visibility_qualified_path_modules_are_recursively_bundled()
-> Result<(), Box<dyn std::error::Error>> {
    for visibility in [
        "pub(crate)",
        "pub(self)",
        "pub(super)",
        "pub(in crate::score)",
    ] {
        // Rust の可視性に含まれる :: は Windows のパスには使えない。
        let directory = tempfile::tempdir()?;
        let root = directory.path();
        write(
            root,
            "entry.rs",
            &format!("#[path = \"child.rs\"]\n{visibility} mod child;\n"),
        )?;
        write(root, "child.rs", "fn child() {}\n")?;
        assert_eq!(
            2,
            RustSourceBundle::resolve(&root.join("entry.rs"), root)?
                .files
                .len()
        );
        directory.close()?;
    }
    Ok(())
}
