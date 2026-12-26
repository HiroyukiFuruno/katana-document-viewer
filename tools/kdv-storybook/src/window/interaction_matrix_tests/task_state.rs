use super::*;

#[test]
fn storybook_window_task_click_rebuilds_scene_with_external_state_override()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let source_before = std::fs::read_to_string(&storybook.catalog.fixtures[0].path)?;
    storybook.update_scene(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .as_ref()
        .ok_or_else(|| std::io::Error::other("initial scene missing"))?
        .clone();
    let task = pointer_for_task(&scene, "[ ]")?;
    storybook.scene = Some(scene);
    storybook.scroll_y = task.scroll_y;
    let before = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    let command = StorybookMouse::command_for_click(
        storybook.scene.as_ref().ok_or("scene missing")?,
        task.scroll_y,
        task.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing task command from click"))?;
    let state_id = match command {
        katana_document_viewer::ViewerCommand::Task(command) => {
            let task_target = command
                .task_target
                .ok_or_else(|| std::io::Error::other("task command missing typed target"))?;
            assert_ne!(task_target.state_id, command.target.artifact_id.0);
            task_target.state_id
        }
        _ => return Err(std::io::Error::other("expected task command from click").into()),
    };

    assert!(storybook.apply_canvas_click(task.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert_eq!(
        "[x]",
        node_value_for_state(scene.tree.root(), state_id.as_str())?
    );
    let after = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    let source_after = std::fs::read_to_string(&storybook.catalog.fixtures[0].path)?;
    assert_eq!(
        source_before, source_after,
        "task click must not edit markdown source in Storybook"
    );

    assert!(
        pixel_diff_count(&before, &after) > 64,
        "task click must change rendered KUC checkbox pixels through external state override"
    );
    Ok(())
}

#[test]
fn storybook_window_task_context_menu_selects_marker_through_external_state()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = sample_basic_scene()?;
    let task = pointer_for_task(&scene, "[ ]")?;
    storybook.scene = Some(scene);
    storybook.scroll_y = task.scroll_y;
    let before = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    let right_click =
        StorybookPointer::new(task.pointer.x, task.pointer.y, StorybookMouseButton::Right);
    assert!(storybook.apply_canvas_click(right_click, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("task-context", storybook.last_command_label);

    let blocked_pointer = storybook
        .task_context_menu
        .as_ref()
        .and_then(|menu| menu.test_pointer_for_marker("[-]"))
        .ok_or_else(|| std::io::Error::other("missing blocked context item"))?;
    assert!(storybook.apply_canvas_click(blocked_pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("task", storybook.last_command_label);
    assert!(
        storybook
            .task_state_overrides
            .values()
            .any(|state| *state == ViewerTaskState::Blocked)
    );

    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let after = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    let task_hit_point = (
        task.pointer.x.round() as usize,
        task.pointer.y.round() as usize,
    );
    assert!(
        pixel_diff_count_in_radius(&before, &after, task_hit_point.0, task_hit_point.1, 12) > 16,
        "context menu marker selection must change local checkbox pixels through external state override"
    );
    Ok(())
}

#[test]
fn storybook_window_task_context_menu_selects_every_marker_through_external_state()
-> Result<(), Box<dyn std::error::Error>> {
    for (marker, expected) in [
        ("[ ]", ViewerTaskState::Empty),
        ("[x]", ViewerTaskState::Done),
        ("[/]", ViewerTaskState::Progress),
        ("[-]", ViewerTaskState::Blocked),
    ] {
        let mut storybook = storybook_with_label("katana/sample_basic.md")?;
        let scene = sample_basic_scene()?;
        let task = pointer_for_task(&scene, "[ ]")?;
        storybook.scene = Some(scene);
        storybook.scroll_y = task.scroll_y;

        let right_click =
            StorybookPointer::new(task.pointer.x, task.pointer.y, StorybookMouseButton::Right);
        assert!(storybook.apply_canvas_click(right_click, WINDOW_WIDTH, WINDOW_HEIGHT)?);
        assert_eq!("task-context", storybook.last_command_label);

        let marker_pointer = storybook
            .task_context_menu
            .as_ref()
            .and_then(|menu| menu.test_pointer_for_marker(marker))
            .ok_or_else(|| std::io::Error::other(format!("missing context item {marker}")))?;
        assert!(storybook.apply_canvas_click(marker_pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
        assert_eq!("task", storybook.last_command_label);
        let state_id = only_task_override(&storybook, expected)?;

        storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
        let scene = storybook.scene.as_ref().ok_or("scene missing")?;
        assert_eq!(
            expected.marker(),
            node_value_for_state(scene.tree.root(), state_id.as_str())?,
            "context menu marker {marker} must rebuild KUC node value through external state"
        );
    }
    Ok(())
}

#[test]
fn storybook_window_task_context_menu_updates_only_right_clicked_row()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = sample_basic_scene()?;
    let task = pointer_for_task(&scene, "[/]")?;
    let before_values = task_state_values(scene.tree.root());
    storybook.scene = Some(scene);
    storybook.scroll_y = task.scroll_y;

    let right_click =
        StorybookPointer::new(task.pointer.x, task.pointer.y, StorybookMouseButton::Right);
    assert!(storybook.apply_canvas_click(right_click, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("task-context", storybook.last_command_label);

    let blocked_pointer = storybook
        .task_context_menu
        .as_ref()
        .and_then(|menu| menu.test_pointer_for_marker("[-]"))
        .ok_or_else(|| std::io::Error::other("missing blocked context item"))?;
    assert!(storybook.apply_canvas_click(blocked_pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("task", storybook.last_command_label);
    let state_id = only_task_override(&storybook, ViewerTaskState::Blocked)?;
    assert_eq!(
        Some("[/]"),
        before_values.get(state_id.as_str()).map(String::as_str),
        "context menu action must target the right-clicked progress task row"
    );

    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook.scene.as_ref().ok_or("scene missing")?;
    let after_values = task_state_values(scene.tree.root());
    for (id, before) in before_values {
        let after = after_values
            .get(id.as_str())
            .ok_or_else(|| std::io::Error::other(format!("missing task state {id}")))?;
        if id == state_id {
            assert_eq!("[-]", after, "right-clicked task row must change");
        } else {
            assert_eq!(&before, after, "non-target task row must not change: {id}");
        }
    }
    Ok(())
}
