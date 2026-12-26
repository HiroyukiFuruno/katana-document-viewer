use super::*;

#[test]
fn image_control_action_becomes_image_command() {
    let image_target = target("image-node");
    let command = crate::viewer::ViewerCommandFactory::image_control_from_action(
        image_target.clone(),
        "reveal-in-os",
    );
    let invalid = crate::viewer::ViewerCommandFactory::image_control_from_action(
        image_target.clone(),
        "pan-up",
    );

    assert!(invalid.is_none());
    assert_eq!(
        Some(crate::viewer::ViewerCommand::Image(
            crate::viewer::ImageControlCommand {
                target: image_target,
                action: crate::viewer::ImageControlAction::RevealInOs,
            },
        )),
        command
    );
}

#[test]
fn image_control_action_rejects_unknown_command() {
    assert!(
        crate::viewer::ViewerCommandFactory::image_control_from_action(
            target("image-node"),
            "unknown",
        )
        .is_none()
    );
}

#[test]
fn task_marker_marker_roundtrip() {
    let target = target("task-target");
    let done =
        crate::viewer::ViewerCommandFactory::set_task_state_from_marker(target.clone(), "[x]");
    let unknown =
        crate::viewer::ViewerCommandFactory::set_task_state_from_marker(target.clone(), "[?]");

    assert_eq!(
        Some(crate::viewer::ViewerCommand::Task(
            crate::viewer::TaskStateCommand {
                target,
                task_target: None,
                state: crate::viewer::ViewerTaskState::Done,
            },
        )),
        done
    );
    assert!(unknown.is_none());
}

#[test]
fn diagram_control_action_rejects_unknown_actions() {
    let diagram_target = target("diagram-node");
    let command = crate::viewer::ViewerCommandFactory::diagram_control_from_action(
        diagram_target,
        "does-not-exist",
        false,
    );

    assert!(command.is_none());
}

#[test]
fn diagram_control_action_becomes_diagram_command() {
    let diagram_target = target("diagram-node");
    let command = crate::viewer::ViewerCommandFactory::diagram_control_from_action(
        diagram_target.clone(),
        "pan-up",
        false,
    );
    let invalid = crate::viewer::ViewerCommandFactory::diagram_control_from_action(
        diagram_target.clone(),
        "copy",
        false,
    );

    assert!(invalid.is_none());
    assert_pan_command(
        command,
        &diagram_target,
        crate::viewer::DiagramPanSource::ButtonUp,
    );
}

#[test]
fn diagram_source_copy_action_becomes_host_copy_command() {
    let diagram_target = target("diagram-source-node");
    let command = crate::viewer::ViewerCommandFactory::diagram_control_from_action(
        diagram_target.clone(),
        "copy-source",
        false,
    );

    assert_eq!(
        Some(crate::viewer::ViewerCommand::Host(
            crate::viewer::HostCommand::CopyText(crate::viewer::CopyTextCommand {
                source: crate::viewer::CopyTextSource::DiagramSource,
                target: diagram_target.clone(),
                text: diagram_target.source.raw.text.clone(),
            }),
        )),
        command
    );
}

#[test]
fn code_copy_action_becomes_host_copy_command() {
    let code_target = target("code-node");
    let command = crate::viewer::ViewerCommandFactory::code_control_from_action(
        code_target.clone(),
        "copy-code",
    );
    let invalid =
        crate::viewer::ViewerCommandFactory::code_control_from_action(code_target.clone(), "copy");

    assert!(invalid.is_none());
    assert_eq!(
        Some(crate::viewer::ViewerCommand::Host(
            crate::viewer::HostCommand::CopyText(crate::viewer::CopyTextCommand {
                source: crate::viewer::CopyTextSource::Code,
                target: code_target.clone(),
                text: code_target.source.raw.text.clone(),
            }),
        )),
        command
    );
}

#[test]
fn scroll_to_target_preserves_the_rendered_target() {
    let heading = target("heading-node");
    let command = crate::viewer::ViewerCommandFactory::scroll_to_target(heading.clone());

    assert_eq!(
        crate::viewer::ViewerCommand::ScrollToHeading(crate::viewer::ViewerScrollCommand {
            target: heading,
        }),
        command
    );
}

#[test]
fn fullscreen_action_uses_current_diagram_state() {
    let diagram_target = target("diagram-fullscreen-node");
    let open = crate::viewer::ViewerCommandFactory::diagram_control_from_action(
        diagram_target.clone(),
        "fullscreen",
        false,
    );
    let close = crate::viewer::ViewerCommandFactory::diagram_control_from_action(
        diagram_target.clone(),
        "fullscreen",
        true,
    );

    assert_fullscreen_command(open, &diagram_target, false);
    assert_fullscreen_command(close, &diagram_target, true);
}

#[test]
fn only_fullscreen_diagram_command_requires_host_propagation() {
    let diagram_target = target("diagram-host-propagation-node");
    let fullscreen = diagram_action(diagram_target.clone(), "fullscreen");
    let pan = diagram_action(diagram_target.clone(), "pan-up");
    let zoom = diagram_action(diagram_target.clone(), "zoom-in");
    let reset = diagram_action(diagram_target.clone(), "reset-view");
    let help = diagram_action(diagram_target, "trackpad-help");

    assert_host_propagation(fullscreen, true);
    assert_host_propagation(pan, false);
    assert_host_propagation(zoom, false);
    assert_host_propagation(reset, false);
    assert_host_propagation(help, false);
}

fn diagram_action(
    target: crate::viewer::ViewerTarget,
    action: &str,
) -> Option<crate::viewer::ViewerCommand> {
    crate::viewer::ViewerCommandFactory::diagram_control_from_action(target, action, false)
}
