use super::*;

pub(super) fn contains_input_value(node: &UiNode, value: &str) -> bool {
    if node.kind() == UiNodeKind::Input && node.props().interaction.value == value {
        return true;
    }
    node.children()
        .iter()
        .any(|child| contains_input_value(child, value))
}

pub(super) fn contains_input_value_parts(node: &UiNode, parts: &[&str]) -> bool {
    if node.kind() == UiNodeKind::Input
        && parts
            .iter()
            .all(|part| node.props().interaction.value.contains(part))
    {
        return true;
    }
    node.children()
        .iter()
        .any(|child| contains_input_value_parts(child, parts))
}

pub(super) fn contains_label(node: &UiNode, value: &str) -> bool {
    if node.props().label == value {
        return true;
    }
    node.children()
        .iter()
        .any(|child| contains_label(child, value))
}

pub(super) fn fixture(label: &str) -> StorybookFixture {
    StorybookFixture {
        label: label.to_string(),
        path: PathBuf::from(label),
    }
}

pub(super) fn target(state_id: &str, source_text: &str) -> ViewerTarget {
    target_at(state_id, source_text, 7, "list-node")
}

pub(super) fn target_at(
    state_id: &str,
    source_text: &str,
    line: usize,
    node_id: &str,
) -> ViewerTarget {
    ViewerTarget {
        node_id: KmmNodeId(node_id.to_string()),
        source: source_span_at(source_text, line),
        artifact_id: ArtifactId(state_id.to_string()),
        rect: ViewerRect {
            x: 0.0,
            y: 0.0,
            width: 24.0,
            height: 24.0,
        },
    }
}

pub(super) fn source_span_at(text: &str, line: usize) -> SourceSpan {
    SourceSpan {
        byte_range: ByteRange {
            start: 0,
            end: text.len(),
        },
        line_column_range: LineColumnRange {
            start: LineColumn { line, column: 3 },
            end: LineColumn {
                line,
                column: text.len() + 3,
            },
        },
        raw: RawSnippet {
            text: text.to_string(),
        },
    }
}
