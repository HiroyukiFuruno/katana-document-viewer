use super::super::node_factory_tests_support::{has_style_class, viewer_node};
use super::KucNodeFactory;
use katana_document_viewer::{
    ViewerInteractionConfig, ViewerNodeKind, ViewerTextSpan, ViewerTextStyle,
};
use katana_ui_core::render_model::{UiDimension, UiNodeKind};

#[test]
fn text_node_preserves_current_search_highlight_style() {
    let factory = KucNodeFactory::new(&[], 120);
    let mut node = viewer_node(ViewerNodeKind::Paragraph, "alpha");
    node.spans = vec![ViewerTextSpan::styled(
        "alpha",
        ViewerTextStyle::default().current_highlight(),
    )];

    let ui_node = factory.viewer_node(&node);

    assert!(ui_node.props().text.spans[0].style.highlight);
    assert!(ui_node.props().text.spans[0].style.current_highlight);
}
#[test]
fn inline_code_only_paragraph_uses_code_font_for_width_parity() {
    let factory = KucNodeFactory::new(&[], 120);
    let mut node = viewer_node(ViewerNodeKind::Paragraph, "long inline code");
    node.spans = vec![ViewerTextSpan::styled(
        "long inline code",
        ViewerTextStyle::default().inline_code(),
    )];

    let ui_node = factory.viewer_node(&node);

    assert_eq!("document-code", ui_node.props().font_role);
    assert_eq!("paragraph", ui_node.props().text.role);
}
#[test]
fn document_heading_uses_plain_heading_role_and_code_uses_common_props() {
    let factory = KucNodeFactory::new(&[], 120);
    let mut heading_node = viewer_node(ViewerNodeKind::Heading { level: 2 }, "Title With Space");
    heading_node.spans = vec![ViewerTextSpan::plain("Title With Space".to_string())];
    let heading = factory.viewer_node(&heading_node);
    let code_factory = KucNodeFactory::new(&[], 120).interaction(ViewerInteractionConfig {
        hover_highlight_enabled: false,
        selection_enabled: false,
        image_controls_enabled: false,
        diagram_controls_enabled: false,
        code_controls_enabled: true,
    });
    let code = code_factory.viewer_node(&viewer_node(
        ViewerNodeKind::Code {
            language: Some("rust".to_string()),
        },
        "fn main() {}",
    ));

    assert!(!has_style_class(&heading, "kdv-document-heading"));
    assert!(!heading.props().common.border.visible);
    assert_eq!("Title With Space", heading.props().text.spans[0].text);
    assert_eq!("Title With Space", heading.props().label);
    assert_eq!(UiNodeKind::Stack, code.kind());
    assert!(!has_style_class(&code.children()[0], "kdv-document-code"));
    assert!(code.children()[0].props().common.border.visible);
    assert_eq!(
        UiDimension::Px(24),
        code.children()[0].props().common.padding.left
    );
}
