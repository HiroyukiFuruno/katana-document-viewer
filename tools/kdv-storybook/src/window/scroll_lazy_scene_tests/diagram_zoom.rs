use super::*;

#[test]
fn zoomed_loaded_diagram_wheel_scroll_uses_presented_band_redraw_without_full_fallback()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_diagrams.md"),
        PreviewBuilder::with_diagram_engine(Arc::new(FastDiagramEngine)),
    );
    storybook.update_scene_for_tests(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    storybook.wait_loaded_asset_scene_for_tests(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene_for_tests()
        .cloned()
        .ok_or("loaded scene missing")?;
    let zoom_hit = pointer_for_media_action(&scene, "zoom-in")?;
    storybook.scroll_y_for_tests(zoom_hit.scroll_y);

    assert!(storybook.apply_canvas_click(zoom_hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT,)?);
    let zoomed = storybook
        .diagram_viewports
        .values()
        .any(|state| state.zoom > 1.0);
    assert!(zoomed, "zoom-in control must update diagram viewport state");
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;

    let max_scroll = storybook
        .scene_for_tests()
        .map(|scene| (scene.content_height - preview_viewport_height()).max(0.0))
        .unwrap_or(0.0);
    storybook.scroll_y_for_tests(max_scroll.min(1_800.0));
    storybook.render_cached_scroll_canvas_scaled_for_tests(WINDOW_WIDTH, WINDOW_HEIGHT, 2.0)?;

    let phases = storybook.render_wheel_scroll_cached_frame_phase_times_for_tests(
        -1.0,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        2.0,
    )?;

    assert!(
        !phases.full_preview_redraw_fallback,
        "zoomed loaded diagram wheel scroll must keep the presented band path instead of full preview redraw: {phases:?}"
    );
    Ok(())
}
