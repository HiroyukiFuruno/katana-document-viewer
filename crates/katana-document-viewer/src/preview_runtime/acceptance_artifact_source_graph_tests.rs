use super::acceptance_artifact_source_graph::AcceptanceSources;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn fixture_root(label: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir().join(format!("kdv-acceptance-source-{label}-{nonce}"));
    fs::create_dir(&root)?;
    Ok(root)
}

fn write_fixture(
    root: &std::path::Path,
    name: &str,
    body: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    fs::write(root.join(name), body)?;
    Ok(())
}

#[test]
fn resolves_unquoted_sources_in_order_and_extracts_required()
-> Result<(), Box<dyn std::error::Error>> {
    let root = fixture_root("ordered")?;
    write_fixture(
        &root,
        "entry.sh",
        "source \"$script_dir/first.sh\"\nsource \"$script_dir/second.sh\"\n",
    )?;
    write_fixture(&root, "first.sh", "required=(\ntarget/a.png\n)\n")?;
    write_fixture(&root, "second.sh", "source \"$script_dir/third.sh\"\n")?;
    write_fixture(&root, "third.sh", "echo third\n")?;
    let graph = AcceptanceSources::resolve_acceptance_artifact_sources(&root.join("entry.sh"))?;
    assert_eq!(4, graph.files.len());
    assert_eq!(vec!["target/a.png"], graph.required);
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn real_acceptance_entry_has_nonempty_required_array_and_all_sources()
-> Result<(), Box<dyn std::error::Error>> {
    let repository_root = super::workspace_root()?;
    let entry = repository_root.join("scripts/release/generate-storybook-acceptance-artifact.sh");
    let graph = AcceptanceSources::resolve_acceptance_artifact_sources(&entry)?;
    assert!(!graph.required.is_empty());
    assert!(
        graph
            .files
            .iter()
            .any(|path| path.ends_with("storybook-acceptance-setup.sh"))
    );
    assert!(
        graph
            .required
            .iter()
            .all(|path| path.starts_with("target/"))
    );
    let live_entry =
        repository_root.join("scripts/release/generate-storybook-live-acceptance-artifact.sh");
    let live_graph = AcceptanceSources::resolve_script_sources(&live_entry, false)?;
    assert!(
        live_graph
            .files
            .iter()
            .any(|path| path.ends_with("verify-live-acceptance-png.py"))
    );
    Ok(())
}

#[test]
fn rejects_missing_duplicate_dynamic_outside_and_empty_required()
-> Result<(), Box<dyn std::error::Error>> {
    for (label, entry, child) in [
        ("missing", "source \"$script_dir/no.sh\"\n", None),
        ("dynamic", "source \"$script_dir/$NAME.sh\"\n", None),
        ("outside", "source \"$script_dir/../outside.sh\"\n", None),
        (
            "duplicate",
            "source \"$script_dir/child.sh\"\nsource \"$script_dir/child.sh\"\n",
            Some("echo child\n"),
        ),
        ("empty", "", None),
    ] {
        let root = fixture_root(label)?;
        let required = if label == "empty" {
            "required=(\n)\n"
        } else {
            "required=(\ntarget/a.png\n)\n"
        };
        write_fixture(&root, "entry.sh", &format!("{entry}{required}"))?;
        if let Some(body) = child {
            write_fixture(&root, "child.sh", body)?;
        }
        assert!(
            AcceptanceSources::resolve_acceptance_artifact_sources(&root.join("entry.sh")).is_err()
        );
        fs::remove_dir_all(root)?;
    }
    Ok(())
}

#[test]
fn ignores_source_text_inside_python_heredoc_but_rejects_shell_source()
-> Result<(), Box<dyn std::error::Error>> {
    let root = fixture_root("heredoc")?;
    write_fixture(
        &root,
        "entry.sh",
        "python3 <<'PY'\nsource = package.get(\"source\")\nsource \"$script_dir/fake.sh\"\nPY\nsource $DYNAMIC\n",
    )?;
    assert!(
        AcceptanceSources::resolve_acceptance_artifact_sources(&root.join("entry.sh")).is_err()
    );
    fs::remove_dir_all(root)?;
    Ok(())
}

#[test]
fn rejects_duplicate_required_arrays_and_resolves_python_helpers()
-> Result<(), Box<dyn std::error::Error>> {
    let root = fixture_root("required-and-python")?;
    write_fixture(
        &root,
        "entry.sh",
        "python3 \"$ROOT/scripts/release/helper.py\"\nrequired=(\ntarget/a.png\n)\n",
    )?;
    fs::create_dir(root.join("release"))?;
    write_fixture(&root.join("release"), "helper.py", "print('helper')\n")?;
    let graph = AcceptanceSources::resolve_script_sources(&root.join("entry.sh"), true)?;
    assert!(graph.files.iter().any(|path| path.ends_with("helper.py")));

    write_fixture(
        &root,
        "duplicate.sh",
        "source \"$script_dir/entry.sh\"\nrequired=(\ntarget/b.png\n)\n",
    )?;
    let result = AcceptanceSources::resolve_script_sources(&root.join("duplicate.sh"), false);
    assert!(matches!(result, Err(error) if error.contains("duplicate required array")));
    fs::remove_dir_all(root)?;
    Ok(())
}

#[cfg(unix)]
#[test]
fn rejects_symlinked_source_outside_repository() -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture_root("symlink-outside")?;
    let outside = fixture_root("symlink-target")?;
    write_fixture(&outside, "outside.sh", "echo outside\n")?;
    write_fixture(&root, "entry.sh", "source \"$script_dir/link.sh\"\n")?;
    std::os::unix::fs::symlink(outside.join("outside.sh"), root.join("link.sh"))?;
    assert!(AcceptanceSources::resolve_script_sources(&root.join("entry.sh"), false).is_err());
    fs::remove_dir_all(root)?;
    fs::remove_dir_all(outside)?;
    Ok(())
}
