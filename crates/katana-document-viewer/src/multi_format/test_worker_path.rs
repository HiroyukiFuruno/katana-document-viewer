use std::path::{Path, PathBuf};

pub(super) fn worker_binary_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    find_worker(&std::env::current_exe()?)
        .ok_or_else(|| "office worker binary was not found".into())
}

fn find_worker(executable: &Path) -> Option<PathBuf> {
    let name = if cfg!(windows) {
        "kdv-office-worker.exe"
    } else {
        "kdv-office-worker"
    };
    executable
        .ancestors()
        .skip(1)
        .map(|directory| directory.join(name))
        .find(|candidate| candidate.is_file())
}

#[test]
fn finds_worker_from_cargo_build_directory_layout() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let profile = root.path().join("target/debug");
    let binary_dir = profile.join("build/crate/hash/out");
    std::fs::create_dir_all(&binary_dir)?;
    let worker = profile.join(if cfg!(windows) {
        "kdv-office-worker.exe"
    } else {
        "kdv-office-worker"
    });
    std::fs::write(&worker, b"worker")?;
    assert_eq!(
        find_worker(&binary_dir.join("unit-test")),
        Some(worker.clone())
    );
    assert_eq!(find_worker(&profile.join("deps/unit-test")), Some(worker));
    assert_eq!(find_worker(&root.path().join("unrelated/unit-test")), None);
    Ok(())
}
