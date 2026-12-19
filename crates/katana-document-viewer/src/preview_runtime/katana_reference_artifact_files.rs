use super::reference_audits::PARITY_AUDIT_REQUIREMENTS;
use super::reference_requirements::{
    VIEWER_EXPORT_PARITY_REFERENCE_FILES, VISUAL_PARITY_REFERENCE_FILES,
};
use std::path::Path;

pub(crate) struct ReferenceArtifactFiles;

impl ReferenceArtifactFiles {
    pub(crate) fn reference_artifact_files(
        root: &Path,
    ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let mut files = Vec::new();
        Self::collect_reference_artifact_files(
            root,
            &root.join("assets/reference/katana"),
            &mut files,
        )?;
        Ok(files)
    }

    fn collect_reference_artifact_files(
        root: &Path,
        directory: &Path,
        files: &mut Vec<String>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        for entry in std::fs::read_dir(directory)? {
            let path = entry?.path();
            if path.is_dir() {
                Self::collect_reference_artifact_files(root, &path, files)?;
                continue;
            }
            if path.is_file() && Self::is_audited_reference_artifact(&path) {
                files.push(Self::relative_reference_path(root, &path)?);
            }
        }
        Ok(())
    }

    fn is_audited_reference_artifact(path: &Path) -> bool {
        matches!(
            path.extension().and_then(std::ffi::OsStr::to_str),
            Some("html" | "pdf" | "png")
        )
    }

    pub(crate) fn audited_reference_artifact_files() -> Vec<String> {
        let mut files = Vec::new();
        files.extend(
            VISUAL_PARITY_REFERENCE_FILES
                .iter()
                .map(|path| (*path).to_string()),
        );
        files.extend(
            VIEWER_EXPORT_PARITY_REFERENCE_FILES
                .iter()
                .map(|path| (*path).to_string()),
        );
        files.extend(
            PARITY_AUDIT_REQUIREMENTS
                .iter()
                .map(|requirement| requirement.reference_artifact.to_string()),
        );
        files
    }

    fn relative_reference_path(
        root: &Path,
        path: &Path,
    ) -> Result<String, Box<dyn std::error::Error>> {
        Ok(path
            .strip_prefix(root)?
            .to_string_lossy()
            .replace(std::path::MAIN_SEPARATOR, "/"))
    }

    pub(crate) fn recipe_body<'a>(justfile: &'a str, recipe: &str) -> Result<&'a str, String> {
        let header = format!("{recipe}:");
        let start = justfile
            .find(&header)
            .ok_or_else(|| format!("recipe `{recipe}` not found"))?;
        let tail = &justfile[start..];
        let end = tail
            .find("\n\n")
            .or_else(|| tail.find("\r\n\r\n"))
            .ok_or_else(|| format!("recipe `{recipe}` body not terminated"))?;
        Ok(&tail[..end])
    }
}
