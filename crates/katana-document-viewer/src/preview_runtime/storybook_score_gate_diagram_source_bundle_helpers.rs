use std::path::Path;
type TestResult = Result<(), Box<dyn std::error::Error>>;
use super::{assert_contains_all, rust_source_bundle::RustSourceBundle};

pub(super) fn assert_diagram_media_source_bundle(
    root: &Path,
    document_viewer_root: &Path,
) -> TestResult {
    let node_bundle =
        RustSourceBundle::resolve(&document_viewer_root.join("node_factory.rs"), root)?;
    assert_contains_all(
        "KDV document_viewer media frame row wrapper source bundle",
        &node_bundle.source,
        MEDIA_ROW_REQUIREMENTS,
    );
    assert_media_width(document_viewer_root)?;
    assert_fullscreen_geometry(document_viewer_root)?;
    assert_scroll_tests(root)?;
    assert_window_tests(root)
}

#[test]
fn missing_media_width_source_reports_the_requested_entry() -> TestResult {
    let directory = tempfile::tempdir()?;
    assert!(matches!(assert_media_width(directory.path()),
        Err(error) if error.to_string().contains("node_factory_media_impl.rs")
    ));
    Ok(())
}

fn assert_media_width(document_viewer_root: &Path) -> TestResult {
    let media_impl = RustSourceBundle::resolve(
        &document_viewer_root.join("node_factory_media_impl.rs"),
        document_viewer_root,
    )?
    .source;
    assert_contains_all(
        "KDV document_viewer diagram interactive keeps intrinsic size and export caps",
        &media_impl,
        &[
            "fn diagram_raster_max_width",
            "if self.export_surface",
            "self.max_media_width",
            "return capped_diagram_width(surface.display_width, DIAGRAM_EXPORT_MAX_WIDTH)",
            "fullscreen_diagram_width(",
        ],
    );
    Ok(())
}

fn assert_fullscreen_geometry(document_viewer_root: &Path) -> TestResult {
    let media_geometry =
        std::fs::read_to_string(document_viewer_root.join("node_factory_media_geometry.rs"))?;
    assert_contains_all(
        "KDV document_viewer diagram media geometry keeps KatanA fullscreen/export fit constants",
        &media_geometry,
        &[
            "pub(super) const DIAGRAM_EXPORT_MAX_WIDTH: u32 = 860",
            "const KATANA_FULLSCREEN_PADDING_PX: u32 = 40",
            "pub(super) fn fullscreen_diagram_width",
            "let height_scale = viewport_height",
            "let scale = width_scale.min(height_scale).min(1.0)",
            "saturating_sub(KATANA_FULLSCREEN_PADDING_PX.saturating_mul(2))",
        ],
    );
    Ok(())
}

fn assert_scroll_tests(root: &Path) -> TestResult {
    let scroll_tests = RustSourceBundle::resolve(
        &root.join("tools/kdv-storybook/src/window/scroll_lazy_scene_tests.rs"),
        root,
    )?
    .source;
    assert_contains_all(
        "KDV diagram scroll flake guard",
        &scroll_tests,
        &[
            "struct FastDiagramEngine",
            "PreviewBuilder::with_diagram_engine(Arc::new(FastDiagramEngine))",
            "loaded_diagram_wheel_scroll_uses_presented_band_redraw_without_full_fallback",
            "zoomed_loaded_diagram_wheel_scroll_uses_presented_band_redraw_without_full_fallback",
        ],
    );
    Ok(())
}

fn assert_window_tests(root: &Path) -> TestResult {
    let diagram_window_tests = std::fs::read_to_string(
        root.join("tools/kdv-storybook/src/window_command/tests/diagram.rs"),
    )?;
    assert_contains_all(
        "KDV wide window diagram intrinsic body width guard",
        &diagram_window_tests,
        &[
            "wide_window_diagram_image_surface_keeps_fixed_scale_after_katana_fit_width",
            "KatanA fixed SVG display scale",
            "VIEWER_DIAGRAM_DISPLAY_MAX_WIDTH",
            "expected at least one KatanA-width diagram over 640px",
        ],
    );
    Ok(())
}

const MEDIA_ROW_REQUIREMENTS: &[&str] = &[
    "KATANA_VIEWER_ROW_MAX_WIDTH",
    "media_max_width_uses_katana_viewer_row_width_for_interactive_diagram",
    "interactive_diagram_keeps_intrinsic_body_width_while_row_stays_full_width",
    "image.props().common.width",
    "the full row width belongs to the wrapper",
    "media_max_width_keeps_export_surface_diagram_contract",
    "fullscreen_diagram_keeps_katana_original_size_without_upscaling",
    "fullscreen_diagram_fits_height_inside_katana_padded_viewport",
    "fn uses_media_row_wrapper",
    "matches!(node.kind, ViewerNodeKind::Diagram { .. })",
    "ui_node.kind() == UiNodeKind::ImageSurface",
    "UiVisualRole::MediaFrame | UiVisualRole::ExportMediaFrame",
    "fn media_row_wrapper",
    ".visual_role(visual_role)",
    ".width(width)",
    "diagram_media_row_wrapper_uses_full_katana_row_width_even_without_extra_height",
    "the full-width row owns the media frame background",
    "the full-width row must not upscale the image body",
    "const KATANA_VIEWER_ROW_MAX_WIDTH: u32 = 1168",
    "const EXPORT_MEDIA_MAX_WIDTH: u32 = KATANA_VIEWER_ROW_MAX_WIDTH",
    "const DIAGRAM_MEDIA_MAX_WIDTH: u32 = 860",
];

#[cfg(test)]
mod tests {
    #[test]
    fn missing_scroll_and_window_sources_are_reported() -> std::io::Result<()> {
        let root = tempfile::tempdir()?;
        assert!(super::assert_scroll_tests(root.path()).is_err());
        assert!(super::assert_window_tests(root.path()).is_err());
        Ok(())
    }
}
