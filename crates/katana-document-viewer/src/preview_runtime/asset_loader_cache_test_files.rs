use std::path::{Path, PathBuf};

pub(crate) struct CacheFiles;
impl CacheFiles {
    pub(crate) fn svg_files(root: &Path) -> std::io::Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        let entries = match std::fs::read_dir(root) {
            Ok(entries) => entries,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) =>
            {
                return Ok(files);
            }
            Err(error) => return Err(error),
        };
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            if entry.file_type()?.is_dir() {
                files.extend(Self::svg_files(&path)?);
            } else if path.extension().is_some_and(|ext| ext == "svg") {
                files.push(path);
            }
        }
        Ok(files)
    }
}
