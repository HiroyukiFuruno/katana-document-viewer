use super::*;

#[test]
fn storybook_window_right_aligned_html_link_uses_rendered_hit_rect()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("direct/html-alignment.html")?;
    let scene = direct_html_alignment_scene()?;
    let link = pointer_for_link(&scene, "Right aligned link", "https://example.com")?;
    storybook.scene = Some(scene);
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
    Ok(())
}
