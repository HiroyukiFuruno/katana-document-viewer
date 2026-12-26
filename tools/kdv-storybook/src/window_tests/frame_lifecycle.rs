use super::*;

#[test]
fn frame_size_update_detects_window_resize_after_first_frame() {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: Vec::new(),
        },
        PreviewBuilder::default(),
    );

    assert!(!storybook.update_frame_size(1280, 900));
    assert!(!storybook.update_frame_size(1280, 900));
    assert!(storybook.update_frame_size(1440, 900));
    assert!(storybook.update_frame_size(1440, 960));
}

#[test]
fn frame_size_update_discards_cached_canvases_on_resize() {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    storybook.update_frame_size(1280, 900);
    storybook.frame_cache = Some(StorybookFrameCache::new(Canvas::new_scaled(
        1280, 900, 2.0, 0,
    )));
    let _ = storybook.render_canvas(1280, 900);

    assert!(storybook.frame_cache.is_some());
    assert!(!storybook.sidebar_frame_cache.is_empty());
    assert!(storybook.update_frame_size(1440, 900));
    assert!(storybook.frame_cache.is_none());
    assert!(storybook.sidebar_frame_cache.is_empty());
}

#[test]
fn frame_loop_redraws_only_for_visible_state_changes() {
    assert!(!FrameLoopChanges::idle().needs_redraw());
    assert!(FrameLoopChanges::scene_changed().needs_redraw());
    assert!(FrameLoopChanges::input_changed().needs_redraw());
    assert!(FrameLoopChanges::scroll_changed().needs_redraw());
    assert!(FrameLoopChanges::hover_changed().needs_redraw());
    assert!(FrameLoopChanges::asset_changed().needs_redraw());
}

#[test]
fn frame_loop_defers_hover_recalculation_while_preview_scrolls() {
    assert!(!should_update_document_hover_for_loop(false, true, true));
    assert!(!should_update_document_hover_for_loop(true, false, true));
    assert!(should_update_document_hover_for_loop(false, true, false));
    assert!(should_update_document_hover_for_loop(true, false, false));
}

#[test]
fn scene_refresh_is_not_needed_for_redraw_only_input() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample_basic.md"),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1000, 900)?;

    assert!(!storybook.scene_refresh_needed(false));
    assert!(storybook.scene_refresh_needed(true));
    Ok(())
}
