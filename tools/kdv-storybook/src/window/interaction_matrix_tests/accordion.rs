use super::*;

#[test]
fn storybook_window_accordion_hover_draws_block_hover_surface()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = sample_basic_scene()?;
    let accordion = pointer_for_accordion(&scene)?;
    storybook.scene = Some(scene);
    storybook.scroll_y = accordion.scroll_y;

    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        accordion.pointer.x,
        accordion.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert_hover_surface_increased(&normal, &hovered, "accordion");
    Ok(())
}

#[test]
fn storybook_window_accordion_hover_click_open_and_close_use_same_kuc_action_rect()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = sample_basic_scene()?;
    let accordion_node_id =
        first_accordion_node_id(scene.tree.root()).ok_or("accordion node missing")?;
    assert_eq!(
        Some(false),
        accordion_open_state(scene.tree.root(), accordion_node_id.as_str()),
        "sample_basic details must start closed"
    );
    let accordion = pointer_for_accordion(&scene)?;
    storybook.scene = Some(scene);
    storybook.scroll_y = accordion.scroll_y;

    let closed = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        accordion.pointer.x,
        accordion.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            accordion.pointer.x,
            accordion.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        )
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert_hover_surface_increased(&closed, &hovered, "accordion open");

    assert!(storybook.apply_canvas_click(accordion.pointer, WINDOW_WIDTH, WINDOW_HEIGHT,)?);
    assert_eq!("accordion", storybook.last_command_label);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let opened_scene = storybook.scene.as_ref().ok_or("scene missing")?.clone();
    assert_eq!(
        Some(true),
        accordion_open_state(opened_scene.tree.root(), accordion_node_id.as_str()),
        "accordion click must rebuild the KUC scene into open state"
    );
    let opened = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert_accordion_body_changed(&closed, &opened, &accordion, "open");

    let close_hit = pointer_for_accordion(&opened_scene)?;
    storybook.scroll_y = close_hit.scroll_y;
    let opened_for_close = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            close_hit.pointer.x,
            close_hit.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        )
    );
    assert!(storybook.apply_canvas_click(close_hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT,)?);
    assert_eq!("accordion", storybook.last_command_label);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let closed_again_scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert_eq!(
        Some(false),
        accordion_open_state(closed_again_scene.tree.root(), accordion_node_id.as_str()),
        "second accordion click must rebuild the KUC scene into closed state"
    );
    let closed_again = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert_accordion_body_changed(&opened_for_close, &closed_again, &close_hit, "close");
    Ok(())
}

#[test]
fn storybook_window_accordion_click_updates_body_visibility_pixels()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("direct/html-alignment.html")?;
    let scene = direct_html_alignment_scene()?;
    let accordion = pointer_for_accordion(&scene)?;
    let accordion_node_id =
        first_accordion_node_id(scene.tree.root()).ok_or("accordion node missing")?;
    assert_eq!(
        Some(true),
        accordion_open_state(scene.tree.root(), accordion_node_id.as_str()),
        "direct html fixture must start with open details"
    );

    storybook.scene = Some(scene);
    storybook.scroll_y = accordion.scroll_y;
    let before = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert!(storybook.apply_canvas_click(accordion.pointer, WINDOW_WIDTH, WINDOW_HEIGHT,)?);
    assert_eq!("accordion", storybook.last_command_label);
    storybook.update_scene_for_refresh(WINDOW_WIDTH, WINDOW_HEIGHT)?;
    let after_scene = storybook.scene.as_ref().ok_or("scene missing")?;
    assert_eq!(
        Some(false),
        accordion_open_state(after_scene.tree.root(), accordion_node_id.as_str()),
        "accordion click must rebuild the KUC scene into closed state"
    );
    let after = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    let body_region_x = SIDEBAR_WIDTH + 24;
    let body_region_y = accordion.pointer.y.round() as usize + 16;
    let body_region_width = WINDOW_WIDTH.saturating_sub(SIDEBAR_WIDTH + 48);
    let body_region_height = WINDOW_HEIGHT.saturating_sub(body_region_y);
    assert!(
        pixel_diff_count_in_rect(
            &before,
            &after,
            body_region_x,
            body_region_y,
            body_region_width,
            body_region_height,
        ) > 64,
        "accordion close must change pixels in the body area below the header"
    );
    assert!(
        pixel_diff_count(&before, &after) > 64,
        "accordion close must change rendered body pixels"
    );
    Ok(())
}

fn assert_accordion_body_changed(
    before: &crate::canvas::Canvas,
    after: &crate::canvas::Canvas,
    accordion: &crate::mouse::mouse_test_support::PointerHit,
    label: &str,
) {
    let body_region_x = SIDEBAR_WIDTH + 24;
    let body_region_y = accordion.pointer.y.round() as usize + 16;
    let body_region_width = WINDOW_WIDTH.saturating_sub(SIDEBAR_WIDTH + 48);
    let body_region_height = WINDOW_HEIGHT.saturating_sub(body_region_y);
    assert!(
        pixel_diff_count_in_rect(
            before,
            after,
            body_region_x,
            body_region_y,
            body_region_width,
            body_region_height,
        ) > 64,
        "accordion {label} must change pixels in the body area below the header"
    );
    assert!(
        pixel_diff_count(before, after) > 64,
        "accordion {label} must change rendered body pixels"
    );
}
