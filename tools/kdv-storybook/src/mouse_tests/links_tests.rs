use super::*;

#[test]
fn document_command_uses_neutral_storybook_label() {
    assert_eq!(
        "document",
        StorybookMouse::command_label(&ViewerCommand::Document(DocumentViewerCommand::Previous))
    );
}

#[test]
fn mouse_left_click_on_list_markdown_link_returns_real_link_command()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_basic_scene()?;
    let hit = pointer_for_link(&scene, "Normal link", "https://github.com")?;

    let command = StorybookMouse::command_for_click(
        &scene,
        hit.scroll_y,
        hit.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing link command"))?;

    let ViewerCommand::Link(link) = command else {
        return Err(std::io::Error::other("expected link command").into());
    };
    assert_eq!("https://github.com", link.uri);
    assert_ne!("storybook-interaction-node", link.target.node_id.0);
    assert!(link.target.source.raw.text.contains("Normal link"));
    Ok(())
}

#[test]
fn mouse_left_click_on_footnote_reference_returns_internal_scroll_command()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_basic_scene()?;
    let hit = pointer_for_link(&scene, "[1]", "#fn-1")?;

    let command = StorybookMouse::command_for_click(
        &scene,
        hit.scroll_y,
        hit.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing footnote command"))?;

    let ViewerCommand::ScrollToHeading(scroll) = command else {
        return Err(std::io::Error::other("expected internal scroll command").into());
    };
    assert!(
        scroll
            .target
            .source
            .raw
            .text
            .contains("First footnote content")
    );
    Ok(())
}

#[test]
fn mouse_left_click_on_footnote_backlink_returns_internal_scroll_command()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_basic_scene()?;
    let hit = pointer_for_link(&scene, "↩", "#fnref-1")?;

    let command = StorybookMouse::command_for_click(
        &scene,
        hit.scroll_y,
        hit.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing footnote backlink command"))?;

    let ViewerCommand::ScrollToHeading(scroll) = command else {
        return Err(std::io::Error::other("expected internal scroll command").into());
    };
    assert!(
        scroll.target.source.raw.text.contains("[^1]"),
        "backlink must scroll to the footnote reference source: {:?}",
        scroll.target.source.raw.text
    );
    Ok(())
}

#[test]
fn mouse_right_click_does_not_open_link() -> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_basic_scene()?;
    let mut hit = pointer_for_link(&scene, "Normal link", "https://github.com")?;
    hit.pointer.button = StorybookMouseButton::Right;

    let command = StorybookMouse::command_for_click(
        &scene,
        hit.scroll_y,
        hit.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    );

    assert!(command.is_none());
    Ok(())
}

#[test]
fn mouse_click_uses_external_scroll_for_scroll_independent_scene()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = build_scroll_independent_scene("katana/sample_basic.md")?;
    assert_eq!(0, scene.tree.root().props().scroll_area.offset_y);
    let (hit, scroll_y) = scrolled_visible_link_hit(&scene)?;
    assert!(scroll_y > 0.0);
    let pointer = pointer_for_visible_hit(&hit, scroll_y);

    let command =
        StorybookMouse::command_for_click(&scene, scroll_y, pointer, WINDOW_WIDTH, WINDOW_HEIGHT)
            .ok_or_else(|| std::io::Error::other("missing link command with external scroll"))?;

    let ViewerCommand::Link(link) = command else {
        return Err(std::io::Error::other("expected link command with external scroll").into());
    };
    assert!(!link.uri.trim().is_empty());
    Ok(())
}
