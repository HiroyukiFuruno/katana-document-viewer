use super::*;

#[test]
fn sidebar_tree_scroll_does_not_move_preview_scroll() {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_many_katana_labels(),
        PreviewBuilder::default(),
    );
    storybook.scroll_y = 120.0;

    assert!(storybook.apply_sidebar_scroll(-1.0, 24.0, 900));

    assert_eq!(120.0, storybook.scroll_y);
    assert!(storybook.sidebar_scroll.tree_y > 0);
    assert_eq!(0, storybook.sidebar_scroll.settings_y);
}

#[test]
fn sidebar_scroll_rejects_unrendered_sidebar_content_y_inset() {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_many_katana_labels(),
        PreviewBuilder::default(),
    );
    storybook.scroll_y = 120.0;

    assert!(!storybook.apply_sidebar_scroll(-1.0, 2.0, 900));
    assert!(!storybook.apply_sidebar_scroll(-1.0, 898.0, 900));

    assert_eq!(120.0, storybook.scroll_y);
    assert_eq!(0, storybook.sidebar_scroll.tree_y);
    assert_eq!(0, storybook.sidebar_scroll.settings_y);
}

#[test]
fn preview_scroll_updates_document_scroll_for_tall_content()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1000, 640)?;
    let content_height = storybook
        .scene
        .as_ref()
        .ok_or("scene missing")?
        .content_height;
    assert!(content_height > 640.0);

    assert!(storybook.apply_preview_scroll(-1.0, 640));

    assert!(storybook.scroll_y > 0.0);
    Ok(())
}

#[test]
fn preview_scroll_accumulates_subpixel_trackpad_delta_without_redraw()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1000, 640)?;
    storybook.scroll_y = 120.0;

    assert!(!storybook.apply_preview_scroll(-0.01, 640));
    assert_eq!(120.0, storybook.scroll_y);

    assert!(!storybook.apply_preview_scroll(-0.01, 640));
    assert_eq!(120.0, storybook.scroll_y);

    assert!(storybook.apply_preview_scroll(-0.01, 640));
    assert_eq!(121.0, storybook.scroll_y);
    Ok(())
}

#[test]
fn scene_resize_clamps_preview_scroll_to_new_viewport_bounds()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1000, 640)?;
    let initial_height = storybook
        .scene
        .as_ref()
        .ok_or("scene missing")?
        .content_height;

    storybook.scroll_y = initial_height + 1000.0;
    storybook.update_scene(1000, 1200)?;
    assert_preview_scroll_within_scene(&storybook, 1200)?;

    storybook.scroll_y = initial_height + 1000.0;
    storybook.update_scene_loaded(1000, 1200)?;
    assert_preview_scroll_within_scene(&storybook, 1200)?;
    Ok(())
}
