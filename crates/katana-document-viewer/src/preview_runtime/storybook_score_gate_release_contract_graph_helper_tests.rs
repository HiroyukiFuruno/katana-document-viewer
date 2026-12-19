use std::fs;

use super::release_contract_graph_helper::decode_release_contract_paths;

fn fixture() -> Result<tempfile::TempDir, Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let release = root.path().join("scripts/release");
    fs::create_dir_all(&release)?;
    fs::write(release.join("release_contract_a.py"), "pass\n")?;
    fs::write(release.join("release_contract_b.py"), "pass\n")?;
    Ok(root)
}

fn json(paths: &[&str]) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(paths)
}

#[test]
fn accepts_canonical_graph_paths() -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture()?;
    let paths = decode_release_contract_paths(
        root.path(),
        true,
        &json(&[
            "scripts/release/release_contract_a.py",
            "scripts/release/release_contract_b.py",
        ])?,
        b"",
    )?;
    assert_eq!(paths.len(), 2);
    Ok(())
}

#[test]
fn rejects_bad_graph_output() -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture()?;
    for output in [b"not-json".as_slice(), b"[]".as_slice()] {
        assert!(decode_release_contract_paths(root.path(), true, output, b"").is_err());
    }
    assert!(decode_release_contract_paths(root.path(), false, b"[]", b"failed").is_err());
    Ok(())
}

#[test]
fn rejects_noncanonical_duplicate_and_missing_paths() -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture()?;
    for output in [
        json(&[
            "scripts/release/release_contract_b.py",
            "scripts/release/release_contract_a.py",
        ])?,
        json(&[
            "scripts/release/release_contract_a.py",
            "scripts/release/release_contract_a.py",
        ])?,
        json(&["scripts/release/./release_contract_a.py"])?,
        json(&["scripts\\release\\release_contract_a.py"])?,
        json(&["scripts/release/release_contract_missing.py"])?,
    ] {
        assert!(decode_release_contract_paths(root.path(), true, &output, b"").is_err());
    }
    Ok(())
}

#[test]
fn rejects_a_directory_in_place_of_a_graph_source() -> Result<(), Box<dyn std::error::Error>> {
    let root = fixture()?;
    let directory = "scripts/release/release_contract_folder.py";
    fs::create_dir(root.path().join(directory))?;
    let error = decode_release_contract_paths(root.path(), true, &json(&[directory])?, b"");
    assert!(matches!(error, Err(e) if e.to_string().contains(directory)));
    Ok(())
}
