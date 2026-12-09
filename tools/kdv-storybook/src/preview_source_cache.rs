use crate::catalog::{FixtureIoError, StorybookFixture};
use crate::preview_build_support::PreviewBuildSupport;
use katana_document_viewer::MarkdownSource;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Default)]
pub(crate) struct PreviewSourceCache {
    entries: BTreeMap<PathBuf, CachedSourceEntry>,
    hits: usize,
    misses: usize,
}

impl PreviewSourceCache {
    pub(crate) fn source_for_fixture(
        &mut self,
        fixture: &StorybookFixture,
    ) -> Result<MarkdownSource, Box<dyn std::error::Error>> {
        let signature = SourceFileSignature::read(&fixture.path)?;
        if let Some(entry) = self.entries.get(&fixture.path)
            && entry.signature == signature
        {
            self.hits += 1;
            return Ok(entry.source.clone());
        }
        let source = PreviewBuildSupport::source_for_fixture(fixture)?;
        self.entries.insert(
            fixture.path.clone(),
            CachedSourceEntry {
                signature,
                source: source.clone(),
            },
        );
        self.misses += 1;
        Ok(source)
    }

    #[cfg(test)]
    pub(crate) const fn stats(&self) -> PreviewSourceCacheStats {
        PreviewSourceCacheStats {
            hits: self.hits,
            misses: self.misses,
        }
    }
}

struct CachedSourceEntry {
    signature: SourceFileSignature,
    source: MarkdownSource,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct SourceFileSignature {
    len: u64,
    modified: SystemTime,
}

impl SourceFileSignature {
    fn read(path: &Path) -> Result<Self, FixtureIoError> {
        std::fs::metadata(path)
            .and_then(|metadata| {
                Ok(Self {
                    len: metadata.len(),
                    modified: metadata.modified()?,
                })
            })
            .map_err(|err| FixtureIoError::new("metadata", path, err))
    }
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PreviewSourceCacheStats {
    pub(crate) hits: usize,
    pub(crate) misses: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_io_reports_path_operation_and_os_cause() -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        #[cfg(unix)]
        let path = {
            let actual = dir.path().join("actual");
            std::fs::create_dir(&actual)?;
            let alias = dir.path().join("alias");
            std::os::unix::fs::symlink(&actual, &alias)?;
            alias.join("missing.md")
        };
        #[cfg(not(unix))]
        let path = dir.path().join("missing.md");
        let fixture = StorybookFixture {
            label: "missing".into(),
            path: path.clone(),
        };
        let mut cache = PreviewSourceCache::default();
        let missing_metadata = cache
            .source_for_fixture(&fixture)
            .err()
            .ok_or("unexpected fixture metadata")?;
        let missing_path = PreviewBuildSupport::source_for_fixture(&fixture)
            .err()
            .ok_or("unexpected fixture source")?;
        std::fs::write(&path, [0xff])?;
        let unreadable = cache
            .source_for_fixture(&fixture)
            .err()
            .ok_or("invalid UTF-8 was accepted")?;
        let canonical_path = path.canonicalize()?;
        for (error, operation, expected_path, kind) in [
            (
                missing_metadata,
                "metadata",
                &path,
                std::io::ErrorKind::NotFound,
            ),
            (
                missing_path,
                "canonicalize",
                &path,
                std::io::ErrorKind::NotFound,
            ),
            (
                unreadable,
                "read",
                &canonical_path,
                std::io::ErrorKind::InvalidData,
            ),
        ] {
            assert!(error.to_string().contains(operation));
            assert!(
                error
                    .to_string()
                    .contains(expected_path.to_string_lossy().as_ref())
            );
            let source = error
                .source()
                .ok_or("missing I/O cause")?
                .downcast_ref::<std::io::Error>()
                .ok_or("unexpected cause type")?;
            assert_eq!(source.kind(), kind);
        }
        Ok(())
    }
}
