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

#[cfg(all(test, unix))]
mod png_tests {
    use crate::canvas::Canvas;
    use crate::window::window_clipboard_smoke::{write_canvas_png, write_stage_canvas_png};
    use std::io::ErrorKind;
    use std::os::unix::fs::symlink;

    #[test]
    fn sidebar_png_enoent_identifies_each_destination_and_allows_same_path_reuse()
    -> Result<(), Box<dyn std::error::Error>> {
        let root = tempfile::tempdir()?;
        let output = root.path().join("sidebar-large.png");
        let canvas = Canvas::new(2, 2, 0x123456);
        for stage in [
            "file-hover",
            "file-click",
            "settings-hover",
            "",
            "settings-click",
        ] {
            let write = || {
                if stage.is_empty() {
                    write_canvas_png(&output, &canvas)
                } else {
                    write_stage_canvas_png(&output, stage, &canvas)
                }
            };
            let path = if stage.is_empty() {
                output.clone()
            } else {
                root.path().join(format!("sidebar-large-{stage}.png"))
            };
            // 消失した出力先を実ファイル操作で再現し、失敗した書き込みを識別する。
            symlink(root.path().join("missing").join("frame.png"), &path)?;
            let error = write().err().ok_or("missing destination was accepted")?;
            assert_eq!(error.kind(), ErrorKind::NotFound);
            let message = error.to_string();
            assert!(message.contains("operation=create-png"), "{message}");
            assert!(message.contains(&path.display().to_string()), "{message}");
            std::fs::remove_file(&path)?;
            write()?;
            let first = std::fs::read(&path)?;
            assert_eq!(image::image_dimensions(&path)?, (2, 2));
            write()?;
            assert_eq!(first, std::fs::read(&path)?);
        }
        Ok(())
    }
}
