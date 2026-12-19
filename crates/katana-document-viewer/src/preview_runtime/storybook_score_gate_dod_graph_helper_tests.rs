use std::{ffi::OsStr, fs};

use super::dod_graph_helper::{decode_graph_output, run_graph_with};

fn fixture() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let release = root.path().join("scripts/release");
    fs::create_dir_all(&release)?;
    fs::write(release.join("dod_a.py"), "pass\n")?;
    fs::write(release.join("dod_b.py"), "pass\n")?;
    Ok(root)
}

fn json(paths: &[&str]) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(paths)
}

#[test]
fn accepts_sorted_existing_canonical_paths() -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture()?;
    let paths = decode_graph_output(
        root.path(),
        true,
        &json(&["scripts/release/dod_a.py", "scripts/release/dod_b.py"])?,
        b"",
    )?;
    assert_eq!(paths.len(), 2);
    assert!(paths.iter().all(|path| path.is_file()));
    Ok(())
}

#[test]
fn rejects_nonzero_and_invalid_json() -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture()?;
    assert!(decode_graph_output(root.path(), false, b"[]", b"helper failed").is_err());
    assert!(decode_graph_output(root.path(), true, b"not json", b"").is_err());
    assert!(decode_graph_output(root.path(), true, b"[]", b"").is_err());
    Ok(())
}

#[test]
fn rejects_noncanonical_duplicate_and_missing_paths() -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture()?;
    for values in [
        json(&["scripts/release/dod_b.py", "scripts/release/dod_a.py"])?,
        json(&["scripts/release/dod_a.py", "scripts/release/dod_a.py"])?,
        json(&["scripts/release/./dod_a.py"])?,
        json(&["scripts\\release\\dod_a.py"])?,
        json(&["../dod_a.py"])?,
        json(&["scripts/release/dod_missing.py"])?,
    ] {
        assert!(decode_graph_output(root.path(), true, &values, b"").is_err());
    }
    Ok(())
}

#[test]
fn rejects_external_path_and_helper_start_failure() -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture()?;
    let outside = tempfile::tempdir()?;
    let absolute = outside.path().join("dod_outside.py");
    fs::write(&absolute, "pass\n")?;
    let values = serde_json::to_vec(&[absolute.to_string_lossy().to_string()])?;
    assert!(decode_graph_output(root.path(), true, &values, b"").is_err());
    assert!(run_graph_with(root.path(), OsStr::new("definitely-missing-python"), &[]).is_err());
    Ok(())
}

#[cfg(unix)]
#[test]
fn rejects_symlink_escaping_repository() -> Result<(), Box<dyn std::error::Error>> {
    use std::os::unix::fs::symlink;
    let root = fixture()?;
    let outside = tempfile::tempdir()?;
    let target = outside.path().join("dod_outside.py");
    fs::write(&target, "pass\n")?;
    symlink(target, root.path().join("scripts/release/dod_escape.py"))?;
    let values = json(&["scripts/release/dod_escape.py"])?;
    assert!(decode_graph_output(root.path(), true, &values, b"").is_err());
    Ok(())
}
