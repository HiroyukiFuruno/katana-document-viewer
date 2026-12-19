use super::{assert_contains_all, rust_source_bundle::RustSourceBundle};

pub(super) fn assert_diagram_media_source_bundle(
    root: &std::path::Path,
    document_viewer_root: &std::path::Path,
) -> Result<(), Box<dyn std::error::Error>> {
    let node_bundle =
        RustSourceBundle::resolve(&document_viewer_root.join("node_factory.rs"), root)?;
    assert_contains_all(
        "KDV document_viewer media frame row wrapper source bundle",
        &node_bundle.source,
        MEDIA_ROW_REQUIREMENTS,
    );
    assert_scroll_tests(root)?;
    assert_window_tests(root)
}

fn assert_scroll_tests(root: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let scroll_tests = std::fs::read_to_string(
        root.join("tools/kdv-storybook/src/window/scroll_lazy_scene_tests.rs"),
    )?;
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

fn assert_window_tests(root: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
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
