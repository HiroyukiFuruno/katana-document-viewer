use super::*;

pub(super) fn preview_output(
    content: &str,
) -> Result<katana_document_viewer::PreviewOutput, katana_document_viewer::PreviewError> {
    preview_output_with_content_height(content, CONTENT_HEIGHT)
}

pub(super) fn preview_output_with_content_height(
    content: &str,
    content_height: f32,
) -> Result<katana_document_viewer::PreviewOutput, katana_document_viewer::PreviewError> {
    preview_output_with_config(content, content_height, PreviewConfig::default())
}

pub(super) fn preview_output_with_mode(
    content: &str,
    mode: ViewerMode,
) -> Result<katana_document_viewer::PreviewOutput, katana_document_viewer::PreviewError> {
    preview_output_with_config(
        content,
        CONTENT_HEIGHT,
        PreviewConfig {
            mode,
            ..PreviewConfig::default()
        },
    )
}

pub(super) fn preview_output_with_config(
    content: &str,
    content_height: f32,
    preview_config: PreviewConfig,
) -> Result<katana_document_viewer::PreviewOutput, katana_document_viewer::PreviewError> {
    PreviewOutputFactory::from_source(
        &MarkdownSource {
            content: content.to_string(),
            document_id: Some("storybook.md".to_string()),
        },
        &preview_config,
        content_height,
    )
}

pub(super) fn long_document() -> String {
    (0..LONG_DOCUMENT_PARAGRAPH_COUNT)
        .map(|index| format!("paragraph {index}"))
        .collect::<Vec<_>>()
        .join("\n\n")
}

pub(super) fn config() -> KucViewerConfig {
    KucViewerConfig::new(
        "storybook-host",
        ViewerViewport {
            width: VIEWPORT_WIDTH,
            height: VIEWPORT_HEIGHT,
        },
    )
}

pub(super) fn render_area() -> UiTreeRenderArea {
    UiTreeRenderArea {
        x: 0,
        y: 0,
        width: RENDER_AREA_WIDTH,
        height: RENDER_AREA_HEIGHT,
        scroll_y: 0.0,
    }
}

pub(super) fn assert_alert_contract(
    kind: &str,
    expected_label: &str,
    expected_color: &str,
    expected_tone: UiTone,
) -> Result<(), Box<dyn std::error::Error>> {
    let output = preview_output(&format!("> [!{kind}]\n> body"))?;
    let plan = DocumentViewerStorybookHost::default().project(&output, &config())?;
    let alert = find_alert_node(plan.paint_request.tree().root())
        .ok_or_else(|| std::io::Error::other("missing alert node"))?;

    assert_eq!("alert", alert.props().text.role);
    assert_eq!(expected_label, alert.props().label);
    assert_eq!(expected_color, alert.props().common.border.color_token);
    assert_eq!(expected_tone, alert.props().severity);
    Ok(())
}

pub(super) fn find_alert_node(node: &UiNode) -> Option<&UiNode> {
    if node.props().text.role == "alert" {
        return Some(node);
    }
    node.children().iter().find_map(find_alert_node)
}
