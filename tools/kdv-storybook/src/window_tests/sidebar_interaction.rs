use super::*;

#[test]
fn sidebar_tree_hover_updates_kuc_file_tree_hover_state() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_many_katana_labels(),
        PreviewBuilder::default(),
    );
    let (x, y) = tree_fixture_click_point(&storybook, 3, 900)?;

    assert!(storybook.update_sidebar_tree_hover_for_canvas_point(x, y, 1000, 900));
    assert_eq!(
        Some("katana/group/file-3.md"),
        storybook.file_tree_state.hovered_item_id()
    );

    let (settings_x, settings_y) = settings_section_click_point(&storybook, "display", 900)?;
    assert!(
        storybook.update_sidebar_tree_hover_for_canvas_point(settings_x, settings_y, 1000, 900)
    );
    assert_eq!(None, storybook.file_tree_state.hovered_item_id());
    Ok(())
}

#[test]
fn sidebar_tree_hover_reuses_kuc_interaction_for_cursor_lookup()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_many_katana_labels(),
        PreviewBuilder::default(),
    );
    let (x, y) = tree_fixture_click_point(&storybook, 3, 900)?;

    assert!(storybook.sidebar_interaction_cache.is_none());
    assert!(storybook.update_sidebar_tree_hover_for_canvas_point(x, y, 1000, 900));
    let cached = storybook
        .sidebar_interaction_cache
        .clone()
        .ok_or("sidebar interaction cache missing")?;
    let cursor = storybook.cursor_for_canvas_point(x, y, 1000, 900);

    assert_eq!(UiCursor::Pointer, cursor);
    assert_eq!(Some(cached), storybook.sidebar_interaction_cache);
    Ok(())
}

#[test]
fn sidebar_scroll_clears_kuc_interaction_cache() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_many_katana_labels(),
        PreviewBuilder::default(),
    );
    let (x, y) = tree_fixture_click_point(&storybook, 3, 900)?;

    assert!(storybook.update_sidebar_tree_hover_for_canvas_point(x, y, 1000, 900));
    assert!(storybook.sidebar_interaction_cache.is_some());
    assert!(storybook.apply_sidebar_scroll(-1.0, 24.0, 900));

    assert!(storybook.sidebar_interaction_cache.is_none());
    Ok(())
}

#[test]
fn sidebar_directory_toggle_does_not_invalidate_preview_scene()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1000, 900)?;
    assert!(storybook.scene.is_some());

    assert!(storybook.apply_sidebar_hit(
        SidebarHitResult::FileTree(FileTreeAction::ToggleDirectory {
            directory_id: "katana/group".to_string()
        }),
        1000,
        900,
    )?);

    assert!(storybook.scene.is_some());
    assert!(!storybook.scene_refresh_needed(false));
    Ok(())
}
