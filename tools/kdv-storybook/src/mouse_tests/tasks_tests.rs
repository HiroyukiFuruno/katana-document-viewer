use super::*;

#[test]
fn mouse_left_click_on_task_checkbox_toggles_task() -> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_basic_scene()?;
    let hit = pointer_for_task(&scene, "[ ]")?;

    let command = StorybookMouse::command_for_click(
        &scene,
        hit.scroll_y,
        hit.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing task command"))?;

    let ViewerCommand::Task(task) = command else {
        return Err(std::io::Error::other("expected task command").into());
    };
    assert_eq!(ViewerTaskState::Done, task.state);
    let task_target = task
        .task_target
        .as_ref()
        .ok_or_else(|| std::io::Error::other("task command missing typed target"))?;
    assert_eq!(task.target.node_id, task_target.node_id);
    assert!(task_target.state_id.starts_with("ui-task-state:"));
    assert_ne!("storybook-interaction-node", task.target.node_id.0);
    assert_ne!(task_target.state_id, task.target.artifact_id.0);
    assert!(task.target.source.raw.text.contains("[ ]"));
    Ok(())
}

#[test]
fn mouse_left_click_on_task_row_body_toggles_task() -> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_basic_scene()?;
    let hit = task_row_body_hit(&scene, "[ ]")?;
    let scroll_y = (hit.rect.y as f32 - 120.0).max(0.0);
    let (_, center_y) = hit.center_point();
    let area = StorybookPreviewArea::for_window(WINDOW_WIDTH, WINDOW_HEIGHT, scroll_y);
    let (x, y) = area
        .canvas_point_for_document_point(hit.rect.x as f32 + hit.rect.width as f32 - 8.0, center_y);
    let pointer = StorybookPointer::new(x, y, StorybookMouseButton::Left);

    let command =
        StorybookMouse::command_for_click(&scene, scroll_y, pointer, WINDOW_WIDTH, WINDOW_HEIGHT)
            .ok_or_else(|| std::io::Error::other("missing task row command"))?;

    let ViewerCommand::Task(task) = command else {
        return Err(std::io::Error::other("expected task command from row body").into());
    };
    assert_eq!(ViewerTaskState::Done, task.state);
    assert!(task.target.source.raw.text.contains("[ ]"));
    Ok(())
}

#[test]
fn mouse_task_context_menu_selection_sets_task_state() -> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_basic_scene()?;
    let mut hit = pointer_for_task(&scene, "[ ]")?;
    hit.pointer.button = StorybookMouseButton::Right;
    let menu = super::super::task_context_menu::StorybookTaskContextMenu::open(
        &scene,
        hit.scroll_y,
        hit.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing task context menu"))?;
    let pointer = menu
        .test_pointer_for_marker("[-]")
        .ok_or_else(|| std::io::Error::other("missing blocked item"))?;
    let command = menu
        .command_for_pointer(pointer)
        .ok_or_else(|| std::io::Error::other("missing context command"))?;

    let ViewerCommand::Task(task) = command else {
        return Err(std::io::Error::other("expected task command").into());
    };
    assert_eq!(ViewerTaskState::Blocked, task.state);
    assert_ne!("storybook-interaction-node", task.target.node_id.0);
    Ok(())
}
