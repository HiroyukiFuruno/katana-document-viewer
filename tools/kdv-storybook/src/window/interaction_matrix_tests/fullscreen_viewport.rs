use super::*;

#[test]
fn storybook_window_internal_diagram_control_hover_draws_kuc_border()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let scene = sample_diagram_controls_scene()?;
    let hit = pointer_for_internal_diagram_action(&scene, "zoom-in")?;

    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;
    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        hit.pointer.x,
        hit.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT
    ));
    let staged_control = storybook
        .scene
        .as_ref()
        .ok_or("diagram scene must remain installed")?
        .tree
        .with_hovered_node_id(storybook.hovered_action_node_id.as_ref());
    let hovered_action_node_id = storybook
        .hovered_action_node_id
        .as_ref()
        .ok_or("resolved internal control id must remain installed")?;
    let hovered_control = find_node_by_id(staged_control.root(), hovered_action_node_id)
        .ok_or("resolved internal control must remain in the staged render tree")?;
    assert!(hovered_control.props().interaction.hovered);
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    let normal_count = color_count(&normal, KUC_DARK_HOVER_BORDER);
    let hovered_count = color_count(&hovered, KUC_DARK_HOVER_BORDER);
    let diff = pixel_diff_count(&normal, &hovered);
    assert!(
        hovered_count > normal_count && diff > 0,
        "internal diagram hover must paint KUC border: normal={normal_count} hovered={hovered_count} diff={diff} hovered_action={:?}",
        storybook.hovered_action_node_id
    );
    Ok(())
}

#[test]
fn storybook_window_diagram_fullscreen_click_updates_viewport_state()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let scene = sample_diagram_controls_scene()?;
    let hit = pointer_for_media_action(&scene, "fullscreen")?;

    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;
    let normal_display_width = max_image_surface_display_width_milli(
        storybook
            .scene
            .as_ref()
            .ok_or_else(|| std::io::Error::other("normal diagram scene missing"))?
            .tree
            .root(),
    )
    .ok_or_else(|| std::io::Error::other("normal diagram surface missing"))?;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            hit.pointer.x,
            hit.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT
        )
    );
    assert!(storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("diagram:fullscreen", storybook.last_command_label);
    let fullscreen_open = storybook
        .diagram_viewports
        .values()
        .any(|state| state.fullscreen_open);
    assert!(
        fullscreen_open,
        "fullscreen click must open diagram viewport"
    );
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("fullscreen scene missing"))?;
    let fullscreen_display_width = max_image_surface_display_width_milli(scene.tree.root())
        .ok_or_else(|| std::io::Error::other("fullscreen diagram surface missing"))?;
    let fullscreen_actions = media_host_action_debug_values(&scene.tree);
    let fullscreen_viewport_key = storybook
        .diagram_viewports
        .iter()
        .find_map(|(node_id, state)| state.fullscreen_open.then_some(node_id.clone()))
        .ok_or_else(|| std::io::Error::other("fullscreen viewport missing"))?;
    let fullscreen_max_width_milli = (WINDOW_WIDTH.saturating_sub(80) as u32) * 1000;
    assert!(
        fullscreen_display_width > 0
            && fullscreen_display_width <= fullscreen_max_width_milli
            && fullscreen_display_width <= normal_display_width,
        "fullscreen scene must use KatanA padded fit without upscaling: normal={normal_display_width} fullscreen={fullscreen_display_width} max={fullscreen_max_width_milli} viewports={:?} actions={:?} widths={:?}",
        storybook.diagram_viewports,
        fullscreen_actions,
        image_surface_debug_values(scene.tree.root())
    );
    assert_eq!(
        vec![
            format!("{fullscreen_viewport_key}:fullscreen"),
            format!("{fullscreen_viewport_key}:fullscreen")
        ],
        fullscreen_actions,
        "fullscreen scene must render only active diagram controls: backdrop close and top-right close"
    );
    assert_fullscreen_close_hit_uses_katana_contract(&scene)?;
    let fullscreen_frame = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    let visible_pixels = visible_fullscreen_pixels(&fullscreen_frame);
    assert!(
        visible_pixels > 800,
        "fullscreen scene must render the active diagram and controls inside the viewport, not only a blank backdrop: visible_pixels={visible_pixels} viewports={:?} widths={:?}",
        storybook.diagram_viewports,
        image_surface_debug_values(scene.tree.root())
    );
    let close_hit = pointer_for_fullscreen_close_in_viewport(&scene)?;

    assert!(storybook.apply_canvas_click(close_hit, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    let fullscreen_closed = storybook
        .diagram_viewports
        .values()
        .all(|state| !state.fullscreen_open);
    assert!(
        fullscreen_closed,
        "second fullscreen click must close diagram viewport"
    );
    Ok(())
}
