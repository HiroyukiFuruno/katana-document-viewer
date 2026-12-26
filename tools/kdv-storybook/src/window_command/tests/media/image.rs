use super::*;

#[test]
fn image_control_command_refreshes_scene() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook("direct/kdv-icon.png");
    storybook.update_scene(1000, 900)?;
    let target = media_control_target(&storybook, ViewerMediaControlKind::Image, "zoom-in")?;
    let zoom_command = ViewerCommandFactory::image_control_from_action(target.clone(), "zoom-in")
        .ok_or_else(|| std::io::Error::other("missing image command"))?;

    assert!(storybook.apply_viewer_command(&zoom_command));

    let state = storybook
        .image_viewports
        .get(target.node_id.0.as_str())
        .ok_or_else(|| std::io::Error::other("missing image viewport"))?;
    assert!(state.zoom > 1.0);
    assert!(
        storybook.scene.is_none(),
        "image zoom must invalidate scene so KUC receives the new transform"
    );

    storybook.image_viewports.insert(
        target.node_id.0.clone(),
        DiagramViewportState {
            zoom: 2.0,
            ..DiagramViewportState::default()
        },
    );

    assert!(
        storybook.apply_viewer_command(&ViewerCommand::Image(ImageControlCommand {
            target: target.clone(),
            action: ImageControlAction::Fit,
        },))
    );

    assert_eq!(
        Some(&DiagramViewportState::default()),
        storybook.image_viewports.get(target.node_id.0.as_str())
    );

    storybook.update_scene(1000, 900)?;
    let target = media_control_target(&storybook, ViewerMediaControlKind::Image, "copy")?;
    let command = ViewerCommandFactory::image_control_from_action(target, "copy")
        .ok_or_else(|| std::io::Error::other("missing image command"))?;

    assert!(storybook.apply_viewer_command(&command));

    assert!(
        storybook.scene.is_some(),
        "image copy must not trigger a preview reload"
    );
    assert_eq!("image:copy", storybook.last_command_label);
    Ok(())
}

#[test]
fn image_control_non_reloading_commands_cover_open_copy_and_reveal()
-> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook("direct/kdv-icon.png");
    storybook.update_scene(1000, 900)?;

    for (action, expected_label) in [
        ("open", "image:open"),
        ("copy", "image:copy"),
        ("reveal-in-os", "image:reveal-in-os"),
    ] {
        let target = media_control_target(&storybook, ViewerMediaControlKind::Image, action)?;
        let command = ViewerCommandFactory::image_control_from_action(target, action)
            .ok_or_else(|| std::io::Error::other("missing image command"))?;

        assert!(storybook.apply_viewer_command(&command));
        assert!(
            storybook.scene.is_some(),
            "{action} must not rebuild direct image scene"
        );
        assert_eq!(expected_label, storybook.last_command_label);
    }
    Ok(())
}

#[test]
fn image_control_zoom_out_refreshes_scene() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook("direct/kdv-icon.png");
    storybook.update_scene(1000, 900)?;
    let target = media_control_target(&storybook, ViewerMediaControlKind::Image, "zoom-out")?;
    storybook.image_viewports.insert(
        target.node_id.0.clone(),
        DiagramViewportState {
            zoom: 2.0,
            ..DiagramViewportState::default()
        },
    );
    let command = ViewerCommandFactory::image_control_from_action(target.clone(), "zoom-out")
        .ok_or_else(|| std::io::Error::other("missing image command"))?;

    assert!(storybook.apply_viewer_command(&command));

    let state = storybook
        .image_viewports
        .get(target.node_id.0.as_str())
        .ok_or_else(|| std::io::Error::other("missing image viewport"))?;
    assert!(state.zoom < 2.0);
    assert!(
        storybook.scene.is_none(),
        "image zoom-out must invalidate scene so KUC receives the new transform"
    );
    Ok(())
}
