use super::*;

#[test]
fn storybook_window_diagram_fullscreen_close_hit_follows_katana_contract()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    storybook.scene = Some(sample_diagram_controls_scene()?);
    click_diagram_control_from_current_scene(&mut storybook, "fullscreen")?;
    assert!(only_diagram_viewport(&storybook)?.fullscreen_open);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("fullscreen scene missing"))?;

    storybook.scroll_y = 0.0;
    let close_hit = assert_fullscreen_close_hit_uses_katana_contract(&scene)?;
    let (document_x, document_y) = close_hit.center_point();
    let (canvas_x, canvas_y) = fullscreen_canvas_point_for_document_point(document_x, document_y);
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(canvas_x, canvas_y, WINDOW_WIDTH, WINDOW_HEIGHT),
        "fullscreen close center must keep pointer cursor from the KUC host-action hit"
    );
    let command = StorybookMouse::command_for_click(
        &scene,
        storybook.scroll_y,
        StorybookPointer::new(canvas_x, canvas_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    );
    assert!(
        matches!(command, Some(ViewerCommand::Diagram(_))),
        "fullscreen close center must resolve to a diagram viewer command"
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(canvas_x, canvas_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    )?);
    assert_eq!("diagram:fullscreen", storybook.last_command_label);
    assert_eq!(
        2,
        storybook.host_events.len(),
        "fullscreen open and close must be the only propagated diagram host events"
    );
    assert!(!only_diagram_viewport(&storybook)?.fullscreen_open);
    Ok(())
}

#[test]
fn storybook_window_diagram_fullscreen_resize_refreshes_scene_before_control_hit()
-> Result<(), Box<dyn std::error::Error>> {
    const RESIZED_WIDTH: usize = WINDOW_WIDTH + 280;
    const RESIZED_HEIGHT: usize = WINDOW_HEIGHT - 120;

    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    storybook.scene = Some(sample_diagram_controls_scene()?);
    click_diagram_control_from_current_scene(&mut storybook, "fullscreen")?;
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    assert!(only_diagram_viewport(&storybook)?.fullscreen_open);

    let size_changed = storybook.update_frame_size(RESIZED_WIDTH, RESIZED_HEIGHT);
    assert!(size_changed);
    assert!(storybook.refresh_scene_before_input_if_needed(
        size_changed,
        RESIZED_WIDTH,
        RESIZED_HEIGHT
    )?);
    let scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("resized fullscreen scene missing"))?;
    let close_hit =
        assert_fullscreen_close_hit_uses_katana_contract_for_size(&scene, RESIZED_WIDTH)?;
    let (document_x, document_y) = close_hit.center_point();
    let (canvas_x, canvas_y) = fullscreen_canvas_point_for_document_point(document_x, document_y);

    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(canvas_x, canvas_y, RESIZED_WIDTH, RESIZED_HEIGHT),
        "fullscreen close hit must follow the current resized viewport before mouse input"
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(canvas_x, canvas_y, StorybookMouseButton::Left),
        RESIZED_WIDTH,
        RESIZED_HEIGHT
    )?);
    assert!(!only_diagram_viewport(&storybook)?.fullscreen_open);
    Ok(())
}

#[test]
fn storybook_window_diagram_fullscreen_backdrop_click_closes_like_katana_input_blocker()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    storybook.scene = Some(sample_diagram_controls_scene()?);
    click_diagram_control_from_current_scene(&mut storybook, "fullscreen")?;
    assert!(only_diagram_viewport(&storybook)?.fullscreen_open);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("fullscreen scene missing"))?;

    storybook.scroll_y = 0.0;
    let backdrop_hit = assert_fullscreen_backdrop_hit_uses_katana_contract(&scene)?;
    let (document_x, document_y) = backdrop_hit.center_point();
    let (canvas_x, canvas_y) = fullscreen_canvas_point_for_document_point(document_x, document_y);

    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(canvas_x, canvas_y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    )?);
    assert_eq!("diagram:fullscreen", storybook.last_command_label);
    assert_eq!(
        2,
        storybook.host_events.len(),
        "fullscreen open and backdrop close must be propagated host events"
    );
    assert!(!only_diagram_viewport(&storybook)?.fullscreen_open);
    Ok(())
}

#[test]
fn storybook_window_diagram_fullscreen_controls_ignore_stale_document_scroll()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    storybook.scene = Some(sample_diagram_controls_scene()?);
    click_diagram_control_from_current_scene(&mut storybook, "fullscreen")?;
    assert!(only_diagram_viewport(&storybook)?.fullscreen_open);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("fullscreen scene missing"))?;

    storybook.scroll_y = 420.0;
    let zoom_hit = pointer_for_internal_diagram_action_in_viewport(&scene, "zoom-in")?;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(zoom_hit.x, zoom_hit.y, WINDOW_WIDTH, WINDOW_HEIGHT,),
        "fullscreen diagram controls must use viewport coordinates even if document scroll remains"
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(zoom_hit.x, zoom_hit.y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    )?);
    assert!(
        only_diagram_viewport(&storybook)?.zoom > 1.0,
        "fullscreen zoom-in must dispatch from the KUC internal control hit"
    );

    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("fullscreen scene missing after zoom"))?;
    storybook.scroll_y = 420.0;
    let close_hit = pointer_for_fullscreen_close_in_viewport(&scene)?;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(close_hit.x, close_hit.y, WINDOW_WIDTH, WINDOW_HEIGHT,),
        "fullscreen close must use viewport coordinates even if document scroll remains"
    );
    assert!(storybook.apply_canvas_click(
        StorybookPointer::new(close_hit.x, close_hit.y, StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    )?);
    assert!(!only_diagram_viewport(&storybook)?.fullscreen_open);
    Ok(())
}
