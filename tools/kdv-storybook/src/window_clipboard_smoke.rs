use super::{StorybookError, StorybookWindow};
use crate::layout::StorybookPreviewArea;
use crate::mouse::{StorybookHostActionHits, StorybookMouseButton, StorybookPointer};
use image::ImageEncoder;
use katana_document_viewer::{ViewerMode, ViewerSlideshowControlAction};
use std::path::{Path, PathBuf};

pub(super) fn require_frame_diff(
    before: &crate::canvas::Canvas,
    after: &crate::canvas::Canvas,
    message: &str,
) -> Result<(), StorybookError> {
    if pixel_diff_count(before, after) <= 64 {
        return Err(message.to_string().into());
    }
    Ok(())
}

pub(super) fn write_stage_canvas_png(
    output: &Path,
    stage: &str,
    canvas: &crate::canvas::Canvas,
) -> std::io::Result<()> {
    write_canvas_png(&stage_path(output, stage), canvas)
}

fn stage_path(output: &Path, stage: &str) -> PathBuf {
    let parent = output.parent().unwrap_or_else(|| Path::new(""));
    let stem = output
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("kdv-storybook-slideshow-smoke");
    let extension = output
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("png");
    parent.join(format!("{stem}-{stage}.{extension}"))
}

pub(super) fn write_canvas_png(path: &Path, canvas: &crate::canvas::Canvas) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent).map_err(|error| io_context("create-dir", parent, error))?;
    }
    let file =
        std::fs::File::create(path).map_err(|error| io_context("create-png", path, error))?;
    let encoder = image::codecs::png::PngEncoder::new(file);
    encoder
        .write_image(
            &canvas_rgba(canvas),
            canvas.width() as u32,
            canvas.height() as u32,
            image::ColorType::Rgba8.into(),
        )
        .map_err(|error| match error {
            image::ImageError::IoError(source) => io_context("encode-png", path, source),
            error => io_context("encode-png", path, std::io::Error::other(error.to_string())),
        })
}

fn io_context(operation: &str, path: &Path, error: std::io::Error) -> std::io::Error {
    let kind = error.kind();
    std::io::Error::new(
        kind,
        format!(
            "stage=canvas-png operation={operation} output_path={} source={error}",
            path.display()
        ),
    )
}

pub(super) fn write_canvas_png_with_current_alias(
    path: &Path,
    canvas: &crate::canvas::Canvas,
) -> std::io::Result<()> {
    write_canvas_png(path, canvas)?;
    write_canvas_png(&current_alias_path(path), canvas)
}

fn current_alias_path(output: &Path) -> PathBuf {
    let parent = output.parent().unwrap_or_else(|| Path::new(""));
    let stem = output
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("kdv-storybook-smoke");
    let extension = output
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("png");
    parent.join(format!("{stem}-current.{extension}"))
}

fn canvas_rgba(canvas: &crate::canvas::Canvas) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(std::mem::size_of_val(canvas.pixels()));
    for color in canvas.pixels() {
        let [_, red, green, blue] = color.to_be_bytes();
        rgba.extend_from_slice(&[red, green, blue, u8::MAX]);
    }
    rgba
}

pub(super) fn pixel_diff_count(
    left: &crate::canvas::Canvas,
    right: &crate::canvas::Canvas,
) -> usize {
    left.pixels()
        .iter()
        .zip(right.pixels().iter())
        .filter(|(left, right)| left != right)
        .count()
}

#[cfg(test)]
mod tests {
    use super::{current_alias_path, write_canvas_png};
    use crate::canvas::Canvas;
    use std::path::Path;

    #[test]
    fn current_alias_path_keeps_smoke_name_visible() {
        assert_eq!(
            Path::new("target/kdv-storybook-window-diagram-smoke-current.png"),
            current_alias_path(Path::new("target/kdv-storybook-window-diagram-smoke.png"))
        );
    }

    #[test]
    fn canvas_png_io_failure_keeps_stage_operation_and_path()
    -> Result<(), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let blocked_parent = directory.path().join("blocked-parent");
        std::fs::write(&blocked_parent, b"file")?;
        let output = blocked_parent.join("sidebar.png");
        let error = write_canvas_png(&output, &Canvas::new(1, 1, 0))
            .err()
            .ok_or("invalid PNG path was accepted")?;
        let message = error.to_string();
        assert!(message.contains("stage=canvas-png"), "{message}");
        assert!(message.contains("operation=create-dir"), "{message}");
        assert!(message.contains("blocked-parent"), "{message}");
        Ok(())
    }
}

#[path = "window_clipboard_smoke/selection.rs"]
mod selection;
#[path = "window_clipboard_smoke/slideshow.rs"]
mod slideshow;
