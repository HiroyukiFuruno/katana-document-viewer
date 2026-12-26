use super::*;

#[test]
fn frame_loop_keeps_fast_polling_while_asset_is_pending() {
    let idle_delay = FrameLoopChanges::idle().delay(false);
    let pending_delay = FrameLoopChanges::idle().delay(true);
    let active_delay = FrameLoopChanges::scene_changed().delay(false);

    assert!(idle_delay > active_delay);
    assert_eq!(active_delay, pending_delay);
}

#[test]
fn escape_closes_window_only_outside_slideshow_mode() {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        FixtureCatalog {
            fixtures: Vec::new(),
        },
        PreviewBuilder::default(),
    );

    assert!(!storybook.escape_keeps_window_open(true));

    storybook.mode = ViewerMode::Slideshow;

    assert!(storybook.escape_keeps_window_open(true));
}

#[test]
fn scene_rebuild_recomputes_slideshow_pages_for_new_viewport()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    storybook.mode = ViewerMode::Slideshow;

    storybook.update_scene(1000, 420)?;
    let compact_pages = slideshow_max_page(&storybook)?;

    storybook.update_scene(1000, 1000)?;
    let tall_pages = slideshow_max_page(&storybook)?;

    assert!(compact_pages > tall_pages);
    Ok(())
}

#[test]
fn sidebar_mode_setting_rebuilds_scene_as_slideshow() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );

    assert!(storybook.apply_settings_field(StorybookSettingsField::Mode, 1000, 900)?);
    storybook.update_scene(1000, 900)?;

    assert_eq!(ViewerMode::Slideshow, storybook.mode);
    assert_eq!(ViewerMode::Slideshow, storybook_scene_mode(&storybook)?);
    Ok(())
}

#[test]
fn sidebar_mode_canvas_click_rebuilds_scene_as_slideshow() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    let (x, y) = settings_field_click_point(&storybook, StorybookSettingsField::Mode, 900)?;
    let before = storybook.render_canvas(1000, 900);

    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        1000,
        900,
    )?);
    storybook.update_scene(1000, 900)?;
    let after = storybook.render_canvas(1000, 900);

    assert_eq!(ViewerMode::Slideshow, storybook.mode);
    assert_eq!(ViewerMode::Slideshow, storybook_scene_mode(&storybook)?);
    assert!(
        pixel_diff_count(&before, &after) > 64,
        "mode setting click must repaint the visible viewer frame as slideshow"
    );
    Ok(())
}
