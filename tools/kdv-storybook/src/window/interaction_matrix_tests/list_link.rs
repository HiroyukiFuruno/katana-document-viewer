use super::*;

#[test]
fn storybook_window_list_link_hover_and_click_use_same_kuc_action_rect()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook_with_label("katana/sample_basic.md")?;
    let scene = sample_basic_scene()?;
    let link = pointer_for_link(&scene, "Normal link", "https://github.com")?;
    storybook.scene = Some(scene.clone());
    storybook.scroll_y = link.scroll_y;

    let normal = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert!(storybook.update_document_hover_for_canvas_point(
        link.pointer.x,
        link.pointer.y,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    ));
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(
            link.pointer.x,
            link.pointer.y,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        )
    );
    let hovered = storybook.render_canvas(WINDOW_WIDTH, WINDOW_HEIGHT);
    assert_hover_surface_increased(&normal, &hovered, "list link");

    let command = StorybookMouse::command_for_click(
        &scene,
        link.scroll_y,
        link.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing list link command"))?;
    let ViewerCommand::Link(command) = command else {
        return Err(std::io::Error::other("expected list link command").into());
    };
    assert!(
        command.target.source.raw.text.contains("- [Normal link]"),
        "test must exercise the list item link, not a paragraph link"
    );

    assert!(storybook.apply_canvas_click(link.pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?);
    assert_eq!("link", storybook.last_command_label);
    Ok(())
}
