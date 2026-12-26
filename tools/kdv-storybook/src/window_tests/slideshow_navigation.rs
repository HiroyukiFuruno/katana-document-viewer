use super::*;

#[test]
fn slideshow_page_scroll_updates_scene_state_without_scene_rebuild()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    storybook.mode = ViewerMode::Slideshow;
    storybook.update_scene(1000, 900)?;
    let original_scene_key = storybook
        .scene
        .as_ref()
        .ok_or("scene missing")?
        .asset_request_key
        .clone();
    let max_page = storybook
        .scene
        .as_ref()
        .ok_or("scene missing")?
        .slideshow_max_page;
    assert!(max_page > 0);

    let viewport_height = preview_content_height(900) as f32;
    storybook.scroll_y = viewport_height;
    storybook.apply_slideshow_page_scroll(viewport_height);

    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert_eq!(1, scene.slideshow_current_page);
    assert_eq!(original_scene_key, scene.asset_request_key);
    assert!(!storybook.scene_refresh_needed(false));
    Ok(())
}

#[test]
fn slideshow_next_button_click_advances_page_without_scene_rebuild()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    storybook.mode = ViewerMode::Slideshow;
    storybook.update_frame_size(1000, 900);
    storybook.update_scene(1000, 900)?;
    let original_scene_key = storybook
        .scene
        .as_ref()
        .ok_or("scene missing")?
        .asset_request_key
        .clone();
    assert!(slideshow_max_page(&storybook)? > 0);

    let pointer = slideshow_action_pointer(
        storybook.scene.as_ref().ok_or("scene missing")?,
        ViewerSlideshowControlAction::NextPage,
        0.0,
    )?;
    let before = storybook.render_canvas(1000, 900);

    assert!(storybook.apply_canvas_click(pointer, 1000, 900)?);
    let after = storybook.render_canvas(1000, 900);
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert_eq!(1, scene.slideshow_current_page);
    assert_eq!(original_scene_key, scene.asset_request_key);
    assert!(!storybook.scene_refresh_needed(false));
    assert!(
        pixel_diff_count(&before, &after) > 64,
        "slideshow next click must repaint the visible viewer frame"
    );
    Ok(())
}

#[test]
fn slideshow_previous_button_click_works_after_page_scroll()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = slideshow_storybook_at_first_page(1000, 900)?;
    let viewport_height = preview_content_height(900) as f32;
    storybook.scroll_y = viewport_height;
    storybook.apply_slideshow_page_scroll(viewport_height);
    assert_eq!(
        1,
        storybook
            .scene
            .as_ref()
            .ok_or("scene missing")?
            .slideshow_current_page
    );

    let pointer = slideshow_action_pointer(
        storybook.scene.as_ref().ok_or("scene missing")?,
        ViewerSlideshowControlAction::PreviousPage,
        storybook.scroll_y,
    )?;
    let before = storybook.render_canvas(1000, 900);

    assert!(storybook.apply_canvas_click(pointer, 1000, 900)?);
    let after = storybook.render_canvas(1000, 900);
    assert_eq!(
        0,
        storybook
            .scene
            .as_ref()
            .ok_or("scene missing")?
            .slideshow_current_page
    );
    assert!(
        pixel_diff_count(&before, &after) > 64,
        "slideshow previous click must repaint the visible viewer frame"
    );
    Ok(())
}

#[test]
fn slideshow_close_button_click_works_after_page_scroll() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = slideshow_storybook_at_first_page(1000, 900)?;
    let viewport_height = preview_content_height(900) as f32;
    storybook.scroll_y = viewport_height;
    storybook.apply_slideshow_page_scroll(viewport_height);
    let pointer = slideshow_action_pointer(
        storybook.scene.as_ref().ok_or("scene missing")?,
        ViewerSlideshowControlAction::Close,
        storybook.scroll_y,
    )?;
    let before = storybook.render_canvas(1000, 900);

    assert!(storybook.apply_canvas_click(pointer, 1000, 900)?);
    storybook.update_scene(1000, 900)?;
    let after = storybook.render_canvas(1000, 900);
    assert_eq!(ViewerMode::Document, storybook.mode);
    assert_eq!(0.0, storybook.scroll_y);
    assert!(
        pixel_diff_count(&before, &after) > 64,
        "slideshow close click must repaint the visible viewer frame as document"
    );
    Ok(())
}
