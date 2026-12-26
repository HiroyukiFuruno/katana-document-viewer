use super::*;

#[test]
fn diagram_control_keeps_pending_asset_job() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook("katana/sample.md");
    storybook.update_scene(1000, 900)?;
    let pending_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job missing")?
        .key()
        .clone();
    let target = media_control_target(&storybook, ViewerMediaControlKind::Diagram, "fullscreen")?;
    let command =
        ViewerCommandFactory::diagram_control_from_action(target.clone(), "fullscreen", false)
            .ok_or_else(|| std::io::Error::other("missing diagram command"))?;

    assert!(storybook.apply_viewer_command(&command));

    let state = storybook
        .diagram_viewports
        .get(target.node_id.0.as_str())
        .ok_or("diagram viewport state missing")?;
    assert!(state.fullscreen_open);
    let preserved_key = storybook
        .asset_job
        .as_ref()
        .ok_or("asset job must stay pending after diagram control")?
        .key()
        .clone();
    assert_eq!(pending_key, preserved_key);
    assert!(
        storybook.scene.is_none(),
        "diagram control still rebuilds scene so KUC receives viewport state"
    );
    Ok(())
}

#[test]
fn only_diagram_fullscreen_records_host_event() -> Result<(), Box<dyn std::error::Error>> {
    let mut storybook = storybook("katana/sample.md");
    storybook.update_scene(1000, 900)?;
    let fullscreen_target =
        media_control_target(&storybook, ViewerMediaControlKind::Diagram, "fullscreen")?;
    let fullscreen = ViewerCommandFactory::diagram_control_from_action(
        fullscreen_target.clone(),
        "fullscreen",
        false,
    )
    .ok_or_else(|| std::io::Error::other("missing fullscreen command"))?;

    assert!(storybook.apply_viewer_command(&fullscreen));
    assert_eq!(
        vec![StorybookHostEvent::DiagramFullscreen {
            node_id: fullscreen_target.node_id.0.clone(),
            open: true,
        }],
        storybook.host_events
    );

    storybook.host_events.clear();
    let close = ViewerCommandFactory::diagram_control_from_action(
        fullscreen_target.clone(),
        "fullscreen",
        true,
    )
    .ok_or_else(|| std::io::Error::other("missing fullscreen close command"))?;

    assert!(storybook.apply_viewer_command(&close));
    assert_eq!(
        vec![StorybookHostEvent::DiagramFullscreen {
            node_id: fullscreen_target.node_id.0.clone(),
            open: false,
        }],
        storybook.host_events
    );

    storybook.host_events.clear();
    for action in [
        "pan-up",
        "pan-down",
        "pan-left",
        "pan-right",
        "zoom-in",
        "zoom-out",
        "reset-view",
        "trackpad-help",
    ] {
        let command = ViewerCommandFactory::diagram_control_from_action(
            fullscreen_target.clone(),
            action,
            true,
        )
        .ok_or_else(|| std::io::Error::other("missing diagram command"))?;

        assert!(storybook.apply_viewer_command(&command), "{action}");
        assert!(
            storybook.host_events.is_empty(),
            "{action} must stay inside the diagram control layer"
        );
    }
    Ok(())
}
