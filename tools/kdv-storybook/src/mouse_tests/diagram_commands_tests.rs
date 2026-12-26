use super::*;

pub(super) fn assert_diagram_control_command(
    action: &str,
    command: ViewerCommand,
) -> Result<(), Box<dyn std::error::Error>> {
    let ViewerCommand::Diagram(command) = command else {
        return Err(format!("expected diagram command: {action}").into());
    };
    match (action, &command) {
        ("fullscreen", DiagramControlCommand::FullscreenOpen(_)) => {}
        ("pan-up", DiagramControlCommand::Pan(command)) => {
            assert_eq!(
                katana_document_viewer::DiagramPanSource::ButtonUp,
                command.source
            );
        }
        ("pan-down", DiagramControlCommand::Pan(command)) => {
            assert_eq!(
                katana_document_viewer::DiagramPanSource::ButtonDown,
                command.source
            );
        }
        ("pan-left", DiagramControlCommand::Pan(command)) => {
            assert_eq!(
                katana_document_viewer::DiagramPanSource::ButtonLeft,
                command.source
            );
        }
        ("pan-right", DiagramControlCommand::Pan(command)) => {
            assert_eq!(
                katana_document_viewer::DiagramPanSource::ButtonRight,
                command.source
            );
        }
        ("zoom-in", DiagramControlCommand::Zoom(command)) => {
            assert_eq!(
                katana_document_viewer::DiagramZoomSource::ButtonIn,
                command.source
            );
        }
        ("zoom-out", DiagramControlCommand::Zoom(command)) => {
            assert_eq!(
                katana_document_viewer::DiagramZoomSource::ButtonOut,
                command.source
            );
        }
        ("reset-view", DiagramControlCommand::Reset(_)) => {}
        ("trackpad-help", DiagramControlCommand::TrackpadHelp(_)) => {}
        _ => return Err(format!("unexpected diagram command for {action}: {command:?}").into()),
    }
    assert_ne!(
        "storybook-interaction-node",
        diagram_command_target_id(&command)
    );
    Ok(())
}

pub(super) fn diagram_command_target_id(command: &DiagramControlCommand) -> &str {
    match command {
        DiagramControlCommand::FullscreenOpen(target)
        | DiagramControlCommand::FullscreenClose(target)
        | DiagramControlCommand::Reset(target)
        | DiagramControlCommand::TrackpadHelp(target) => target.node_id.0.as_str(),
        DiagramControlCommand::Pan(command) => command.target.node_id.0.as_str(),
        DiagramControlCommand::Zoom(command) => command.target.node_id.0.as_str(),
    }
}
