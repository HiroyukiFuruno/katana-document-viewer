use super::super::node_factory_tests_support::viewer_node;
use super::KucNodeFactory;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{
    ViewerNodeKind, ViewerTextSpan, ViewerTextStyle, ViewerTypographyConfig,
};
use katana_ui_core::render_model::{UiDimension, UiNodeKind, UiTextWrapMode};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeRenderArea;

#[test]
fn text_node_preserves_viewer_inline_spans() {
    let factory = KucNodeFactory::new(&[], 120);
    let mut node = viewer_node(ViewerNodeKind::Paragraph, "bold link");
    node.spans = vec![
        ViewerTextSpan::styled("bold", ViewerTextStyle::default().bold()),
        ViewerTextSpan::linked(
            "link",
            "https://example.com",
            ViewerTextStyle::default().link(),
        ),
    ];

    let ui_node = factory.viewer_node(&node);

    assert!(ui_node.props().text.spans[0].style.bold);
    assert_eq!(
        "https://example.com",
        ui_node.props().text.spans[1].link_target
    );
    assert!(ui_node.props().text.spans[1].style.underline);
}
#[test]
fn paragraph_text_uses_kuc_wrap_contract() {
    let factory = KucNodeFactory::new(&[], 120);
    let node = viewer_node(ViewerNodeKind::Paragraph, "long body line");

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiTextWrapMode::Wrap, ui_node.props().text.wrap);
}
#[test]
fn heading_node_preserves_viewer_inline_code_spans() {
    let factory = KucNodeFactory::new(&[], 120);
    let mut node = viewer_node(
        ViewerNodeKind::Heading { level: 3 },
        r#"1.1 `<h1 align="center">`"#,
    );
    node.spans = vec![
        ViewerTextSpan::plain("1.1 "),
        ViewerTextSpan::styled(
            r#"<h1 align="center">"#,
            ViewerTextStyle::default().inline_code(),
        ),
    ];

    let ui_node = factory.viewer_node(&node);

    assert_eq!("heading-3", ui_node.props().text.role);
    assert_eq!(2, ui_node.props().text.spans.len());
    assert!(ui_node.props().text.spans[1].style.inline_code);
    assert!(!ui_node.props().text.spans[1].text.contains('`'));
}
#[test]
fn interactive_text_without_source_line_count_preserves_viewer_height_and_width() {
    let factory = KucNodeFactory::new(&[], 120);
    let node = viewer_node(ViewerNodeKind::Paragraph, "Body");

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiDimension::Px(32), ui_node.props().common.height);
    assert_eq!(UiDimension::Px(120), ui_node.props().common.width);
}
#[test]
fn interactive_paragraph_uses_measured_body_line_height() {
    let factory = KucNodeFactory::new(&[], 120).measured_body_line_height(20.0);
    let mut node = viewer_node(ViewerNodeKind::Paragraph, "Measured body");
    node.rect.height = 46.0;
    node.source.line_column_range.end.line = 2;

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiDimension::Px(40), ui_node.props().common.height);
}
#[test]
fn interactive_text_preserves_non_line_quantized_viewer_height() {
    let factory = KucNodeFactory::new(&[], 120);
    let mut node = viewer_node(ViewerNodeKind::Paragraph, "Windows native body");
    node.rect.height = 42.0;

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiDimension::Px(42), ui_node.props().common.height);
}
#[test]
fn interactive_soft_wrapped_text_keeps_kdv_planned_semantic_hit_height()
-> Result<(), Box<dyn std::error::Error>> {
    let factory = KucNodeFactory::new(&[], 120);
    let mut node = viewer_node(ViewerNodeKind::Paragraph, "Windows native body");
    node.rect.height = 42.0;
    node.source.line_column_range.end.line = 3;

    let ui_node = factory.viewer_node(&node);
    assert_eq!(UiNodeKind::Text, ui_node.kind());
    assert_eq!(UiDimension::Px(42), ui_node.props().common.height);
    assert_eq!(node.node_id.0, ui_node.id().as_str());
    assert_eq!(node.node_id.0, ui_node.props().common.semantic_node_id);
    let hits =
        KucThemeBridge::document_host(ThemeSnapshot::light(), ViewerTypographyConfig::default())
            .document_node_hits(
                &ui_node,
                UiTreeRenderArea {
                    x: 0,
                    y: 0,
                    width: 120,
                    height: 42,
                    scroll_y: 0.0,
                },
            )
            .into_iter()
            .filter(|hit| hit.node_id.as_str() == node.node_id.0)
            .collect::<Vec<_>>();

    assert_eq!(1, hits.len());
    let hit = &hits[0];
    assert_eq!(42, hit.rect.height);
    Ok(())
}
