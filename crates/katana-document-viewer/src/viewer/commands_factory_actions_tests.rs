use super::commands_factory_tests::target;
use super::{ImageControlAction, ViewerCommand, ViewerCommandFactory};

#[test]
fn image_control_actions_map_to_their_public_commands() {
    let target = target("image-actions");
    for (input, expected) in [
        ("fit", ImageControlAction::Fit),
        ("open", ImageControlAction::Open),
        ("copy", ImageControlAction::Copy),
        ("reveal-in-os", ImageControlAction::RevealInOs),
        ("zoom-in", ImageControlAction::ZoomIn),
        ("zoom-out", ImageControlAction::ZoomOut),
    ] {
        let command = ViewerCommandFactory::image_control_from_action(target.clone(), input);
        assert_eq!(
            command,
            Some(ViewerCommand::Image(super::ImageControlCommand {
                target: target.clone(),
                action: expected,
            }))
        );
    }
}

#[test]
fn diagram_control_actions_keep_the_requested_direction_and_target() {
    use super::{DiagramControlCommand, DiagramPanCommand, DiagramPanSource, ViewerVector};

    let target = target("diagram-actions");
    for (input, source) in [
        ("pan-up", DiagramPanSource::ButtonUp),
        ("pan-down", DiagramPanSource::ButtonDown),
        ("pan-left", DiagramPanSource::ButtonLeft),
        ("pan-right", DiagramPanSource::ButtonRight),
    ] {
        assert_eq!(
            ViewerCommandFactory::diagram_control_from_action(target.clone(), input, false),
            Some(ViewerCommand::Diagram(DiagramControlCommand::Pan(
                DiagramPanCommand {
                    target: target.clone(),
                    delta: ViewerVector { x: 0.0, y: 0.0 },
                    source,
                }
            )))
        );
    }
}

#[test]
fn diagram_zoom_actions_preserve_the_target() {
    use super::DiagramControlCommand;

    let target = target("diagram-actions");
    for (input, source) in [
        ("zoom-in", super::DiagramZoomSource::ButtonIn),
        ("zoom-out", super::DiagramZoomSource::ButtonOut),
    ] {
        assert_eq!(
            ViewerCommandFactory::diagram_control_from_action(target.clone(), input, false),
            Some(ViewerCommand::Diagram(DiagramControlCommand::Zoom(
                super::DiagramZoomCommand {
                    target: target.clone(),
                    multiplier: 1.0,
                    source,
                }
            )))
        );
    }
}

#[test]
fn diagram_reset_and_help_actions_preserve_the_target() {
    use super::DiagramControlCommand;

    let target = target("diagram-actions");
    for (input, expected) in [
        ("reset-view", DiagramControlCommand::Reset(target.clone())),
        (
            "trackpad-help",
            DiagramControlCommand::TrackpadHelp(target.clone()),
        ),
    ] {
        assert_eq!(
            ViewerCommandFactory::diagram_control_from_action(target.clone(), input, false),
            Some(ViewerCommand::Diagram(expected))
        );
    }
}
