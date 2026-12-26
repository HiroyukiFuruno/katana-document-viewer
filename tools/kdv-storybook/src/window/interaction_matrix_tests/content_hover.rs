use super::*;

#[test]
fn storybook_window_media_control_hover_draws_interactive_preset_border()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_diagrams.md")?;
    let scene = sample_diagram_controls_scene()?;
    let hit = pointer_for_media_action(&scene, "fullscreen")?;
    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;

    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        hit.pointer.x,
        hit.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    assert!(
        storybook.hovered_node_id.is_some(),
        "plain block hover must resolve a viewer target"
    );
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            hit.pointer.x,
            hit.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        )
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert!(
        pixel_diff_count(&normal, &hovered) > 0,
        "window hover state must change KUC media control pixels"
    );
    assert!(storybook.apply_canvas_click(hit.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("diagram:fullscreen", storybook.last_command_label);
    Ok(())
}

#[test]
fn storybook_window_link_hover_draws_block_hover_surface() -> Result<(), Box<dyn std::error::Error>>
{
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = sample_basic_scene()?;
    let link = pointer_for_link(&scene, "Normal link", "https://github.com")?;
    storybook.scene = Some(scene);
    storybook.scroll_y = link.scroll_y;

    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        link.pointer.x,
        link.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert_hover_surface_increased(&normal, &hovered, "link");
    Ok(())
}

#[test]
fn storybook_window_plain_block_hover_draws_viewer_hover_surface()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = sample_basic_scene()?;
    let hit = pointer_for_plain_block(&scene)?;
    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;

    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        hit.pointer.x,
        hit.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    assert!(
        storybook.hovered_node_id.is_some(),
        "plain block hover must resolve a viewer target"
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);

    assert!(
        pixel_diff_count(&normal, &hovered) > 0,
        "plain block hover must change viewer pixels"
    );
    Ok(())
}

#[test]
fn storybook_window_plain_block_hover_uses_kuc_node_hit_cache()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = sample_basic_scene()?;
    let hit = pointer_for_plain_block(&scene)?;
    storybook.scene = Some(scene);
    storybook.scroll_y = hit.scroll_y;

    assert!(storybook.update_document_hover_for_canvas_point(
        hit.pointer.x,
        hit.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    let hovered_node_id = storybook
        .hovered_node_id
        .as_ref()
        .ok_or_else(|| std::io::Error::other("missing hovered node id"))?;
    let cache = storybook
        .document_interaction_surface_cache
        .as_ref()
        .ok_or_else(|| std::io::Error::other("missing interaction cache"))?;

    assert!(
        cache
            .node_hits
            .iter()
            .any(|hit| hit.node_id.as_str() == hovered_node_id),
        "window hover must resolve viewer hover from KUC node hit cache, hovered={hovered_node_id} cached_hits={}",
        cache.node_hits.len()
    );
    Ok(())
}
