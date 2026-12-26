use super::*;

#[test]
fn storybook_window_every_diagram_control_click_dispatches_from_kuc_hit()
-> Result<(), Box<dyn std::error::Error>> {
    for action in diagram_control_actions() {
        let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
        let scene = sample_diagram_controls_scene()?;
        let hit = pointer_for_media_action(&scene, action)?;
        storybook.scene = Some(scene);
        storybook.scroll_y = hit.scroll_y;

        assert_eq!(
            UiCursor::Pointer,
            storybook.cursor_for_canvas_point(
                hit.pointer.x,
                hit.pointer.y,
                WINDOW_WIDTH,
                WINDOW_HEIGHT
            ),
            "{action} must expose pointer cursor from KUC hit"
        );
        assert!(
            storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?,
            "{action} must dispatch through StorybookWindow click path"
        );
        assert_diagram_window_dispatch(action, &storybook)?;
    }
    Ok(())
}

#[test]
fn storybook_window_diagram_control_click_repaints_viewer_frame()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let scene = sample_diagram_controls_scene()?;
    let hit = pointer_for_media_action(&scene, "fullscreen")?;
    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;
    let before = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert!(storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("diagram:fullscreen", storybook.last_command_label);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let after = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert!(
        pixel_diff_count(&before, &after) > 64,
        "diagram control click must repaint the visible viewer frame"
    );
    Ok(())
}
