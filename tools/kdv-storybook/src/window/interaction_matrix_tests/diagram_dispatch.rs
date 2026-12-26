use super::*;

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

pub(super) fn fullscreen_diagram_overlay_actions() -> [&'static str; 8] {
    [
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

pub(super) fn assert_diagram_window_dispatch(
    action: &str,
    storybook: &super::super::StorybookWindow,
) -> Result<(), Box<dyn std::error::Error>> {
    let expected_label = if action == "fullscreen" {
        "diagram:fullscreen"
    } else {
        "diagram"
    };
    assert_eq!(expected_label, storybook.last_command_label);
    let state = only_diagram_viewport(storybook)?;
    match action {
        "fullscreen" => assert!(state.fullscreen_open, "fullscreen must open viewer"),
        "pan-up" => assert_eq!(-50.0, state.pan.y),
        "pan-down" => assert_eq!(50.0, state.pan.y),
        "pan-left" => assert_eq!(-50.0, state.pan.x),
        "pan-right" => assert_eq!(50.0, state.pan.x),
        "zoom-in" => assert!(state.zoom > 1.0, "zoom-in must enlarge diagram"),
        "zoom-out" => assert!(state.zoom < 1.0, "zoom-out must shrink diagram"),
        "reset-view" => assert_eq!(DiagramViewportState::default(), state),
        "trackpad-help" => assert!(state.help_requested, "help must open help state"),
        other => return Err(format!("unknown diagram control action: {other}").into()),
    }
    Ok(())
}

pub(super) fn assert_diagram_fullscreen_overlay_dispatch(
    action: &str,
    storybook: &super::super::StorybookWindow,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!("diagram", storybook.last_command_label);
    let state = only_diagram_viewport(storybook)?;
    assert!(
        state.fullscreen_open,
        "fullscreen overlay control must keep fullscreen open: {action}"
    );
    match action {
        "pan-up" => assert_eq!(-50.0, state.pan.y),
        "pan-down" => assert_eq!(50.0, state.pan.y),
        "pan-left" => assert_eq!(-50.0, state.pan.x),
        "pan-right" => assert_eq!(50.0, state.pan.x),
        "zoom-in" => assert!(state.zoom > 1.0, "zoom-in must enlarge fullscreen diagram"),
        "zoom-out" => assert!(state.zoom < 1.0, "zoom-out must shrink fullscreen diagram"),
        "reset-view" => assert_eq!(
            DiagramViewportState {
                fullscreen_open: true,
                ..DiagramViewportState::default()
            },
            state
        ),
        "trackpad-help" => assert!(state.help_requested, "help must open help state"),
        other => return Err(format!("unknown fullscreen diagram action: {other}").into()),
    }
    Ok(())
}

pub(super) fn click_diagram_control_from_current_scene(
    storybook: &mut super::super::StorybookWindow,
    action: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let scene = storybook
        .scene
        .clone()
        .ok_or_else(|| std::io::Error::other("diagram scene missing"))?;
    let fullscreen_open = storybook
        .diagram_viewports
        .values()
        .any(|state| state.fullscreen_open);
    let (pointer, scroll_y) = if fullscreen_open {
        let pointer = if action == "fullscreen" {
            pointer_for_fullscreen_close_in_viewport(&scene)?
        } else {
            pointer_for_internal_diagram_action_in_viewport(&scene, action)?
        };
        (pointer, 0.0)
    } else {
        let hit = pointer_for_media_action(&scene, action)?;
        (hit.pointer, hit.scroll_y)
    };
    storybook.scroll_y = scroll_y;
    assert_eq!(
        UiCursor::Pointer,
        storybook.cursor_for_canvas_point(pointer.x, pointer.y, WINDOW_WIDTH, WINDOW_HEIGHT),
        "{action} must keep KUC pointer hit during continuous interaction"
    );
    assert!(
        storybook.apply_canvas_click(pointer, WINDOW_WIDTH, WINDOW_HEIGHT)?,
        "{action} must dispatch from the KUC hit path"
    );
    Ok(())
}
