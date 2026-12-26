use super::*;

#[test]
fn mouse_left_click_on_image_control_returns_image_command()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = direct_image_controls_scene()?;
    let hit = pointer_for_media_action(&scene, "open")?;

    let command = StorybookMouse::command_for_click(
        &scene,
        hit.scroll_y,
        hit.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing image command"))?;

    let ViewerCommand::Image(image) = command else {
        return Err(std::io::Error::other("expected image command").into());
    };
    assert_eq!(ImageControlAction::Open, image.action);
    assert_ne!("storybook-interaction-node", image.target.node_id.0);
    Ok(())
}

#[test]
fn mouse_left_click_on_diagram_control_returns_diagram_command()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_diagram_controls_scene()?;
    let hit = pointer_for_media_action(&scene, "fullscreen")?;

    let command = StorybookMouse::command_for_click(
        &scene,
        hit.scroll_y,
        hit.pointer,
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
    )
    .ok_or_else(|| std::io::Error::other("missing diagram command"))?;

    let ViewerCommand::Diagram(DiagramControlCommand::FullscreenOpen(target)) = command else {
        return Err(std::io::Error::other("expected diagram fullscreen command").into());
    };
    assert_ne!("storybook-interaction-node", target.node_id.0);
    Ok(())
}

#[test]
fn mouse_left_click_on_every_diagram_control_returns_command()
-> Result<(), Box<dyn std::error::Error>> {
    let scene = sample_diagram_controls_scene()?;

    for action in diagram_control_actions() {
        let hit = pointer_for_media_action(&scene, action)?;
        let command = StorybookMouse::command_for_click(
            &scene,
            hit.scroll_y,
            hit.pointer,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
        )
        .ok_or_else(|| std::io::Error::other(format!("missing diagram command: {action}")))?;
        assert_diagram_control_command(action, command)?;
    }
    Ok(())
}

#[test]
fn mouse_left_click_on_slideshow_next_control_returns_slideshow_command()
-> Result<(), Box<dyn std::error::Error>> {
    let scene =
        build_scroll_independent_scene_with_mode("katana/sample.md", ViewerMode::Slideshow)?;
    let action_id = ViewerSlideshowControlAction::NextPage.host_action_id();
    let hit = StorybookHostActionHits::hits(&scene, WINDOW_WIDTH)
        .into_iter()
        .find(|hit| hit.action.action_id == action_id)
        .ok_or_else(|| std::io::Error::other("missing slideshow next host action"))?;
    let pointer = pointer_for_host_action_hit(&hit, 0.0);

    let command =
        StorybookMouse::command_for_click(&scene, 0.0, pointer, WINDOW_WIDTH, WINDOW_HEIGHT)
            .ok_or_else(|| std::io::Error::other("missing slideshow command"))?;

    assert_eq!(
        ViewerCommand::Slideshow(SlideshowCommand::NextPage),
        command
    );
    Ok(())
}

pub(super) fn diagram_control_actions() -> [&'static str; 9] {
    [
        "fullscreen",
        "pan-up",
        "pan-down",
        "pan-left",
        "pan-right",
        "zoom-in",
        "zoom-out",
        "reset-view",
        "trackpad-help",
    ]
}

pub(super) fn task_row_body_hit(
    scene: &crate::preview::PreviewScene,
    marker: &str,
) -> Result<UiTreeHostActionHit, Box<dyn std::error::Error>> {
    let expected_marker = UiTaskMarker::from_marker(marker)
        .ok_or_else(|| std::io::Error::other("unsupported task marker"))?;
    StorybookHostActionHits::hits(scene, WINDOW_WIDTH)
        .into_iter()
        .find(|hit| {
            hit.rect.width >= 80
                && hit
                    .action
                    .task_control_action_from_root(scene.tree.root())
                    .is_some_and(|action| action.current_marker == expected_marker)
        })
        .ok_or_else(|| std::io::Error::other("missing task row body hit").into())
}
