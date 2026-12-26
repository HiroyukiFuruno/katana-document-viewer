use super::*;

#[test]
fn preview_scroll_keeps_current_scene_and_asset_job_scope() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_diagrams.md"),
        PreviewBuilder::with_diagram_engine(Arc::new(FastDiagramEngine)),
    );
    storybook.update_frame_size(1000, 900);
    storybook.update_scene(1000, 900)?;
    let first_stats = storybook.preview.builder_cache_stats()?;
    let first_scene = storybook.scene.clone().ok_or("scene missing")?;
    let first_scope = first_scene.asset_request_key.clone();
    let first_job_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job missing")?
        .key()
        .clone();

    assert!(storybook.apply_preview_scroll(-24.0, 900));
    let _canvas = storybook.render_canvas(1000, 900);
    let scrolled_stats = storybook.preview.builder_cache_stats()?;
    let scrolled_scene = storybook.scene.as_ref().ok_or("scrolled scene missing")?;
    let scrolled_job_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job missing after scroll")?
        .key();

    assert_eq!(
        first_stats.lazy_scene_misses,
        scrolled_stats.lazy_scene_misses
    );
    assert_eq!(first_scope, scrolled_scene.asset_request_key);
    assert_eq!(&first_job_key, scrolled_job_key);
    Ok(())
}

#[test]
fn loaded_diagram_wheel_scroll_uses_presented_band_redraw_without_full_fallback()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_diagrams.md"),
        PreviewBuilder::with_diagram_engine(Arc::new(FastDiagramEngine)),
    );
    storybook.update_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    storybook.wait_loaded_asset_scene_for_tests(FRAME_WIDTH, FRAME_HEIGHT)?;
    let max_scroll = storybook
        .scene_for_tests()
        .map(|scene| (scene.content_height - PREVIEW_HEIGHT).max(0.0))
        .unwrap_or(0.0);
    storybook.scroll_y_for_tests(max_scroll.min(1_800.0));
    storybook.render_cached_scroll_canvas_scaled_for_tests(FRAME_WIDTH, FRAME_HEIGHT, 2.0)?;

    let phases = storybook.render_wheel_scroll_cached_frame_phase_times_for_tests(
        -1.0,
        FRAME_WIDTH,
        FRAME_HEIGHT,
        2.0,
    )?;

    assert!(
        !phases.full_preview_redraw_fallback,
        "loaded diagram wheel scroll must update the presented scroll band without falling back to full preview redraw: {phases:?}"
    );
    Ok(())
}
