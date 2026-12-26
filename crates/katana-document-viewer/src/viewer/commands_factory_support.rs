use super::*;

pub(super) fn assert_pan_command(
    command: Option<crate::viewer::ViewerCommand>,
    target: &crate::viewer::ViewerTarget,
    source: crate::viewer::DiagramPanSource,
) {
    assert!(matches!(
        command,
        Some(crate::viewer::ViewerCommand::Diagram(crate::viewer::DiagramControlCommand::Pan(pan)))
            if pan.target == *target && pan.source == source
    ));
}

pub(super) fn assert_fullscreen_command(
    command: Option<crate::viewer::ViewerCommand>,
    target: &crate::viewer::ViewerTarget,
    opened: bool,
) {
    let expected = if opened {
        crate::viewer::DiagramControlCommand::FullscreenClose(target.clone())
    } else {
        crate::viewer::DiagramControlCommand::FullscreenOpen(target.clone())
    };
    assert_eq!(
        Some(crate::viewer::ViewerCommand::Diagram(expected)),
        command
    );
}

pub(super) fn assert_host_propagation(
    command: Option<crate::viewer::ViewerCommand>,
    expected: bool,
) {
    assert!(matches!(
        command,
        Some(crate::viewer::ViewerCommand::Diagram(command))
            if command.requires_host_propagation() == expected
    ));
}

pub(in crate::viewer) fn target(node_id: &str) -> crate::viewer::ViewerTarget {
    crate::viewer::ViewerTarget {
        node_id: KmmNodeId(node_id.to_string()),
        source: source(node_id),
        artifact_id: ArtifactId(format!("artifact-{node_id}")),
        rect: crate::viewer::ViewerRect {
            x: 1.0,
            y: 2.0,
            width: 30.0,
            height: 12.0,
        },
    }
}

pub(super) fn source(raw: &str) -> SourceSpan {
    SourceSpan {
        byte_range: ByteRange {
            start: 0,
            end: raw.len(),
        },
        line_column_range: LineColumnRange {
            start: LineColumn { line: 1, column: 1 },
            end: LineColumn {
                line: 1,
                column: raw.len() + 1,
            },
        },
        raw: RawSnippet {
            text: raw.to_string(),
        },
    }
}
