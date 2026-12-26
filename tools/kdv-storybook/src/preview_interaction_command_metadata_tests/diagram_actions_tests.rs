use super::*;

pub(super) fn assert_diagram_command_roundtrip(
    action: SceneActionTarget,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_real_target(&action.target);
    let command = ViewerCommandFactory::diagram_control_from_action(
        action.target.clone(),
        &action.action,
        false,
    )
    .ok_or_else(|| std::io::Error::other(format!("missing diagram action: {}", action.action)))?;
    if action.action == "copy-source" {
        let ViewerCommand::Host(katana_document_viewer::HostCommand::CopyText(copy)) = command
        else {
            return Err(std::io::Error::other("expected diagram source copy command").into());
        };
        assert_eq!(
            katana_document_viewer::CopyTextSource::DiagramSource,
            copy.source
        );
        assert_eq!(action.target, copy.target);
        assert_eq!(action.target.source.raw.text, copy.text);
        return Ok(());
    }
    let ViewerCommand::Diagram(command) = command else {
        return Err(std::io::Error::other("expected diagram command").into());
    };
    assert_expected_diagram_command(command, &action)
}

pub(super) fn assert_expected_diagram_command(
    command: DiagramControlCommand,
    action: &SceneActionTarget,
) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        DiagramControlCommand::FullscreenOpen(target) if action.action == "fullscreen" => {
            assert_eq!(action.target, target);
        }
        DiagramControlCommand::Reset(target) if action.action == "reset-view" => {
            assert_eq!(action.target, target);
        }
        DiagramControlCommand::TrackpadHelp(target) if action.action == "trackpad-help" => {
            assert_eq!(action.target, target);
        }
        DiagramControlCommand::Pan(command) => {
            assert_eq!(action.target, command.target);
            assert_eq!(expected_pan_source(&action.action)?, command.source);
        }
        DiagramControlCommand::Zoom(command) => {
            assert_eq!(action.target, command.target);
            assert_eq!(expected_zoom_source(&action.action)?, command.source);
        }
        _ => return Err(std::io::Error::other("unexpected diagram command").into()),
    }
    Ok(())
}

pub(super) fn assert_unique_action_target_pairs(actions: &[SceneActionTarget]) {
    let mut seen = BTreeSet::new();
    for action in actions {
        assert!(
            seen.insert((action.target.node_id.0.clone(), action.action.clone())),
            "{action:#?}"
        );
    }
}

pub(super) fn assert_multiple_diagram_targets(actions: &[SceneActionTarget]) {
    let node_ids = actions
        .iter()
        .map(|action| action.target.node_id.0.as_str())
        .collect::<BTreeSet<_>>();
    assert!(node_ids.len() >= 2, "{node_ids:#?}");
}
