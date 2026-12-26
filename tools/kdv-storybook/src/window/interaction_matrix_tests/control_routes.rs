use super::*;

pub(super) fn assert_tree_view_select_and_toggle() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    let file_id = storybook.catalog.fixtures[1].label.clone();
    let (file_x, file_y) = file_tree_item_point(&storybook, &file_id)?;

    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(file_x, file_y, WINDOW_WIDTH, WINDOW_HEIGHT)
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(file_x, file_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert_eq!(1, storybook.selected_index);
    assert_eq!("select-file", storybook.last_command_label);

    let mut storybook = storybook_with_catalog()?;
    let directory = first_directory_hit(&storybook)?;
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(directory.x, directory.y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert!(storybook.file_tree_state.is_collapsed(&directory.id));
    assert_eq!("toggle-directory", storybook.last_command_label);
    Ok(())
}

pub(super) fn assert_settings_toggle_and_select() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_catalog()?;
    storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;

    let (dark_x, dark_y) = settings_field_point(&storybook, StorybookSettingsField::Dark)?;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(dark_x, dark_y, WINDOW_WIDTH, WINDOW_HEIGHT)
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(dark_x, dark_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    assert!(!storybook.dark);

    let (mode_x, mode_y) = settings_field_point(&storybook, StorybookSettingsField::Mode)?;
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(mode_x, mode_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )?);
    storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    assert_eq!(ViewerMode::Slideshow, storybook.mode);
    assert_eq!(
        ViewerMode::Slideshow,
        storybook.scene.as_ref().ok_or("scene missing")?.mode
    );
    Ok(())
}

pub(super) fn assert_document_link_task_and_accordion() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = sample_basic_scene()?;

    let link = pointer_for_link(&scene, "Normal link", "https://github.com")?;
    storybook.scene = Some(scene.clone());
    storybook.scroll_y = link.scroll_y;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            link.pointer.x,
            link.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT
        )
    );
    assert!(storybook.apply_canvas_click(link.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("link", storybook.last_command_label);

    let accordion = pointer_for_accordion(&scene)?;
    storybook.scroll_y = accordion.scroll_y;
    assert!(storybook.apply_canvas_click(accordion.pointer, WINDOW_WIDTH, WINDOW_HEIGHT,)?);
    let accordion_node_id = first_accordion_override_key(&storybook)?;
    storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let opened_scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert_eq!(
        Some(true),
        accordion_open_state(opened_scene.tree.root(), accordion_node_id.as_str()),
        "accordion click must rebuild the KUC scene into open state"
    );

    storybook.scene = Some(scene.clone());
    let task = pointer_for_task(&scene, "[ ]")?;
    storybook.scroll_y = task.scroll_y;
    assert!(storybook.apply_canvas_click(task.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("task", storybook.last_command_label);
    Ok(())
}
