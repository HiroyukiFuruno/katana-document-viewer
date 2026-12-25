use std::io;
use std::path::{Path, PathBuf};

pub(super) fn create(root: &Path) -> io::Result<PathBuf> {
    let path = root.join("worker-identity");
    std::fs::write(&path, b"isolated-cache-test-worker")?;
    Ok(path)
}
