use super::*;

#[test]
fn storybook_window_diagram_fullscreen_gestures_update_viewport_state()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let scene = sample_diagram_controls_scene()?;
    let hit = pointer_for_media_action(&scene, "fullscreen")?;

    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;
    assert!(storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    assert!(storybook.apply_fullscreen_diagram_drag(ViewerVector { x: 12.0, y: -8.0 }));
    let drag_state = only_diagram_viewport(&storybook)?;
    assert_ne!(drag_state.pan, DiagramViewportState::default().pan);

    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    assert!(storybook.apply_fullscreen_diagram_smooth_scroll(ViewerVector { x: -24.0, y: 18.0 }));
    let smooth_state = only_diagram_viewport(&storybook)?;
    assert_ne!(smooth_state.pan, drag_state.pan);

    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    assert!(storybook.apply_fullscreen_diagram_trackpad_zoom(1.2));
    let zoom_state = only_diagram_viewport(&storybook)?;
    assert!(zoom_state.zoom > DiagramViewportState::default().zoom);
    Ok(())
}

#[test]
fn storybook_window_fullscreen_diagram_held_drag_pans_after_initial_press()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let scene = sample_diagram_controls_scene()?;
    let hit = pointer_for_media_action(&scene, "fullscreen")?;

    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;
    assert!(storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let initial = only_diagram_viewport(&storybook)?;
    assert!(initial.fullscreen_open);

    assert!(!storybook.update_fullscreen_diagram_drag(
        true,
        Some((320.0, 240.0)),
        Some(StorybookMouseButton::Left)
    ));
    assert_eq!(initial.pan, only_diagram_viewport(&storybook)?.pan);

    assert!(storybook.update_fullscreen_diagram_drag(true, Some((352.0, 224.0)), None));
    let dragged = only_diagram_viewport(&storybook)?;
    assert_eq!(32.0, dragged.pan.x);
    assert_eq!(-16.0, dragged.pan.y);

    assert!(!storybook.update_fullscreen_diagram_drag(false, Some((352.0, 224.0)), None));
    assert!(!storybook.update_fullscreen_diagram_drag(true, Some((380.0, 250.0)), None));
    assert_eq!(
        dragged.pan,
        only_diagram_viewport(&storybook)?.pan,
        "re-pressing after release must seed the drag origin before applying pan"
    );
    Ok(())
}

#[test]
fn storybook_window_document_diagram_held_drag_pans_from_kuc_media_hit()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let scene = sample_diagram_controls_scene()?;
    let hit = pointer_for_first_diagram_body(&scene)?;

    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;
    let start = (hit.pointer.x, hit.pointer.y);
    assert!(storybook.update_document_diagram_drag(
        true,
        Some(start),
        Some(StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    assert!(
        storybook.diagram_viewports.is_empty(),
        "initial press seeds the drag origin but must not pan yet"
    );

    assert!(storybook.update_document_diagram_drag(
        true,
        Some((start.0 + 24.0, start.1 - 10.0)),
        None,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    let dragged = only_diagram_viewport(&storybook)?;
    assert_eq!(24.0, dragged.pan.x);
    assert_eq!(-10.0, dragged.pan.y);
    assert!(!dragged.fullscreen_open);
    Ok(())
}

#[test]
fn storybook_window_document_diagram_drag_uses_scroll_aware_kuc_surface_with_root_offset()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let mut scene = sample_diagram_controls_scene()?;
    let base_hit = pointer_for_first_diagram_body(&scene)?;
    let root_offset = base_hit.scroll_y.round().max(1.0) as u32;
    scene.tree = scene.tree.with_scroll_area_offset_y(root_offset);
    let hit = pointer_for_first_visible_diagram_body(&scene, root_offset as f32)?;

    storybook.scene = Some(scene);
    storybook.scroll_y = root_offset as f32;
    let start = (hit.pointer.x, hit.pointer.y);
    assert!(storybook.update_document_diagram_drag(
        true,
        Some(start),
        Some(StorybookMouseButton::Left),
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));

    assert!(storybook.update_document_diagram_drag(
        true,
        Some((start.0 + 18.0, start.1 + 14.0)),
        None,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    let dragged = only_diagram_viewport(&storybook)?;
    assert_eq!(18.0, dragged.pan.x);
    assert_eq!(14.0, dragged.pan.y);
    assert!(!dragged.fullscreen_open);
    Ok(())
}
