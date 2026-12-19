use super::{HtmlImageRef, KucNodeFactory, svg_payload};
use katana_document_viewer::{ViewerHtmlRole, ViewerNode, ViewerNodeKind, ViewerRect};
use katana_markdown_model::{
    ByteRange, KmmNodeId, LineColumn, LineColumnRange, RawSnippet, SourceSpan,
};
use katana_ui_core::render_model::{UiNodeKind, UiVisualRole};

const VALID_SVG_IMAGE: &str = r#"<p align="center"><img src="data:image/svg+xml,%3Csvg%3E%3C%2Fsvg%3E" width="128" alt="icon"></p>"#;
const BROKEN_KATANA_SVG_IMAGE: &str = r#"<p align="center"><img src="data:image/svg+xml,%3Csvg xmlns=%22<http://www.w3.org/2000/svg%22> width=%22128%22 height=%22128%22%3E%3Crect width=%22128%22 height=%22128%22 fill=%22%23ddd%22/%3E%3C/svg%3E" width="128" alt="icon"></p>"#;
const MALFORMED_QUOTED_ATTRIBUTE_IMAGE: &str =
    r#"<p align="center"><img src="custom:payload<broken> visible tail" alt="icon"></p>"#;
const PLAIN_SVG_DATA_URI_TEXT: &str =
    r#"<p>literal data:image/svg+xml,%3Csvg%3E%3C%2Fsvg%3E text</p>"#;
const MAX_MEDIA_WIDTH: u32 = 240;
const HTML_IMAGE_NODE_WIDTH: f32 = 240.0;
const HTML_IMAGE_NODE_HEIGHT: f32 = 32.0;

#[test]
fn parses_valid_svg_data_uri_image() -> Result<(), Box<dyn std::error::Error>> {
    let image = HtmlImageRef::parse(VALID_SVG_IMAGE).ok_or("image should parse")?;

    assert_eq!(Some(128), image.width);
    assert_eq!("<svg></svg>", svg_payload(&image.src).ok_or("svg payload")?);
    Ok(())
}

#[test]
fn malformed_quoted_attribute_falls_back_to_a_text_node() {
    let factory = KucNodeFactory::new(&[], MAX_MEDIA_WIDTH);
    let node = html_node(MALFORMED_QUOTED_ATTRIBUTE_IMAGE);

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiNodeKind::Text, ui_node.kind());
}

#[test]
fn plain_html_svg_data_uri_text_keeps_the_existing_text_fallback() {
    let factory = KucNodeFactory::new(&[], MAX_MEDIA_WIDTH);
    let node = html_node(PLAIN_SVG_DATA_URI_TEXT);

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiNodeKind::Text, ui_node.kind());
    assert_eq!(PLAIN_SVG_DATA_URI_TEXT, ui_node.props().label);
    assert!(ui_node.props().text.spans.is_empty());
}

#[test]
fn interactive_broken_katana_svg_shows_error_without_raw_source() {
    let factory = KucNodeFactory::new(&[], MAX_MEDIA_WIDTH);
    let node = html_node(BROKEN_KATANA_SVG_IMAGE);

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiNodeKind::Text, ui_node.kind());
    assert_eq!("Image could not be displayed", ui_node.props().label);
    assert_eq!("media-error", ui_node.props().text.role);
    assert!(
        !ui_node.props().label.contains(BROKEN_KATANA_SVG_IMAGE)
            && !ui_node
                .props()
                .text
                .spans
                .iter()
                .any(|span| span.text.contains(BROKEN_KATANA_SVG_IMAGE))
    );
}

#[test]
fn export_surface_html_image_keeps_kdv_vertical_media_margin_role() {
    let factory = KucNodeFactory::new(&[], MAX_MEDIA_WIDTH).export_surface(true);
    let node = html_node(BROKEN_KATANA_SVG_IMAGE);

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiNodeKind::ImageSurface, ui_node.kind());
    assert_eq!(UiVisualRole::ExportMediaFrame, ui_node.props().visual_role);
}

#[test]
fn valid_svg_data_uri_still_renders_image_surface() {
    let factory = KucNodeFactory::new(&[], MAX_MEDIA_WIDTH);
    let node = html_node(VALID_SVG_IMAGE);

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiNodeKind::ImageSurface, ui_node.kind());
}

fn html_node(raw: &str) -> ViewerNode {
    ViewerNode {
        node_id: KmmNodeId("html-image-node".to_string()),
        kind: ViewerNodeKind::Html {
            role: ViewerHtmlRole::Centered,
        },
        source: source(raw),
        text: raw.to_string(),
        spans: Vec::new(),
        html_margin_left_px: 0,
        rule_line_offset_px: 0,
        rect: ViewerRect {
            x: 0.0,
            y: 0.0,
            width: HTML_IMAGE_NODE_WIDTH,
            height: HTML_IMAGE_NODE_HEIGHT,
        },
        artifact_id: None,
    }
}

fn source(raw: &str) -> SourceSpan {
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
