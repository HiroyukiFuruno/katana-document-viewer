use super::*;

pub(super) fn interaction(code_controls_enabled: bool) -> ViewerInteractionConfig {
    ViewerInteractionConfig {
        hover_highlight_enabled: false,
        selection_enabled: false,
        image_controls_enabled: false,
        diagram_controls_enabled: false,
        code_controls_enabled,
    }
}

pub(super) fn assert_no_kdv_media_style(node: &katana_ui_core::render_model::UiNode) {
    assert!(
        !has_kdv_media_style(node),
        "unexpected media style class in {:?}",
        node.props().style_classes
    );
}

pub(super) fn has_kdv_media_style(node: &katana_ui_core::render_model::UiNode) -> bool {
    node.props().style_classes.iter().any(|value| {
        value.starts_with("kdv-diagram-")
            || value == "kdv-image-control"
            || value == "kdv-code-control"
    })
}

pub(super) fn has_style_class(node: &katana_ui_core::render_model::UiNode, expected: &str) -> bool {
    node.props()
        .style_classes
        .iter()
        .any(|value| value == expected)
}

pub(super) fn viewer_node(raw: &str) -> ViewerNode {
    ViewerNode {
        node_id: KmmNodeId("code-node".to_string()),
        kind: ViewerNodeKind::Code {
            language: Some("rust".to_string()),
        },
        source: source(raw),
        text: raw.to_string(),
        spans: Vec::new(),
        html_margin_left_px: 0,
        rule_line_offset_px: 0,
        rect: ViewerRect {
            x: 0.0,
            y: 0.0,
            width: CODE_NODE_WIDTH,
            height: CODE_NODE_HEIGHT,
        },
        artifact_id: None,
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
