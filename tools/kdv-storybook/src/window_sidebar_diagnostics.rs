use super::StorybookError;
use std::fmt;

#[derive(Debug)]
struct SidebarStageError {
    stage: &'static str,
    source: StorybookError,
}

impl fmt::Display for SidebarStageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "sidebar screenshot {}: {}",
            self.stage, self.source
        )
    }
}

impl std::error::Error for SidebarStageError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(self.source.as_ref())
    }
}

pub(super) fn context(stage: &'static str, source: impl Into<StorybookError>) -> StorybookError {
    Box::new(SidebarStageError {
        stage,
        source: source.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::context;

    #[test]
    fn failure_reports_stage_and_preserves_original_io_error() {
        let original = std::io::Error::from(std::io::ErrorKind::NotFound);
        let error = context("refresh-scene", original);
        assert!(error.to_string().contains("refresh-scene"));
        let source = error
            .source()
            .and_then(|source| source.downcast_ref::<std::io::Error>());
        assert!(source.is_some_and(|source| source.kind() == std::io::ErrorKind::NotFound));
    }
}
