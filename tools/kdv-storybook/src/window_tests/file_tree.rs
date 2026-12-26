use super::*;

#[test]
fn sidebar_settings_scroll_does_not_move_preview_scroll() {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_many_katana_labels(),
        PreviewBuilder::default(),
    );
    storybook.scroll_y = 120.0;

    assert!(storybook.apply_sidebar_scroll(-1.0, 700.0, 900));

    assert_eq!(120.0, storybook.scroll_y);
    assert_eq!(0, storybook.sidebar_scroll.tree_y);
    assert!(storybook.sidebar_scroll.settings_y > 0);
}

#[test]
fn sidebar_directory_toggle_updates_file_tree_state() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_many_katana_labels(),
        PreviewBuilder::default(),
    );

    assert!(!storybook.file_tree_state.is_collapsed("katana/group"));
    assert!(storybook.apply_sidebar_hit(
        SidebarHitResult::FileTree(FileTreeAction::ToggleDirectory {
            directory_id: "katana/group".to_string()
        }),
        1000,
        900,
    )?);
    assert!(storybook.file_tree_state.is_collapsed("katana/group"));
    Ok(())
}

#[test]
fn sidebar_directory_canvas_click_toggles_file_tree_state() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_many_katana_labels(),
        PreviewBuilder::default(),
    );
    let (x, y) = tree_directory_click_point(&storybook, "katana/group", 900)?;

    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        1000,
        900,
    )?);

    assert!(storybook.file_tree_state.is_collapsed("katana/group"));
    assert_eq!("toggle-directory", storybook.last_command_label);
    Ok(())
}

#[test]
fn sidebar_file_canvas_click_selects_fixture() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_many_katana_labels(),
        PreviewBuilder::default(),
    );
    let (x, y) = tree_fixture_click_point(&storybook, 3, 900)?;

    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        1000,
        900,
    )?);

    assert_eq!(3, storybook.selected_index);
    assert_eq!("select-file", storybook.last_command_label);
    Ok(())
}

#[test]
fn sidebar_file_canvas_click_rebuilds_viewer_scene_for_selected_fixture()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with_real_labels(&["katana/sample.md", "katana/sample_basic.md"]),
        PreviewBuilder::default(),
    );
    storybook.update_scene(1000, 900)?;
    let first_document_id = scene_document_id(&storybook)?.to_string();
    assert!(first_document_id.ends_with("assets/fixtures/katana/sample.md"));
    assert!(scene_contains_label(&storybook, "comprehensive sample"));
    assert!(!scene_contains_label(&storybook, "core Markdown rendering"));

    let (x, y) = tree_fixture_click_point(&storybook, 1, 900)?;
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(x, y, StorybookMouseButton::Left),
        1000,
        900,
    )?);
    storybook.update_scene(1000, 900)?;

    assert_eq!(1, storybook.selected_index);
    assert_eq!("select-file", storybook.last_command_label);
    let second_document_id = scene_document_id(&storybook)?;
    assert!(second_document_id.ends_with("assets/fixtures/katana/sample_basic.md"));
    assert_ne!(first_document_id, second_document_id);
    assert!(scene_contains_label(&storybook, "core Markdown rendering"));
    assert!(!scene_contains_label(&storybook, "comprehensive sample"));
    Ok(())
}
