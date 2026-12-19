use super::super::node_factory_tests_support::viewer_node;
use super::KucNodeFactory;
use katana_document_viewer::{ViewerHtmlRole, ViewerNodeKind};
use katana_ui_core::render_model::UiDimension;

#[test]
fn text_roles_cover_html_nodes() {
    let factory = KucNodeFactory::new(&[], 120);
    assert_html_text_role(
        &factory,
        ViewerHtmlRole::Centered,
        "html-centered-preview",
        "center",
    );
    assert_html_text_role(
        &factory,
        ViewerHtmlRole::Generic,
        "html-block-preview",
        "html",
    );
    assert_html_text_role(
        &factory,
        ViewerHtmlRole::Right,
        "html-right-preview",
        "right",
    );
    assert_html_text_role(&factory, ViewerHtmlRole::Left, "html-left-preview", "left");
}

#[test]
fn markdown_text_nodes_preserve_planner_content_origin_only_in_interactive_preview() {
    for kind in [
        ViewerNodeKind::Heading { level: 1 },
        ViewerNodeKind::Paragraph,
    ] {
        let mut node = viewer_node(kind, "origin");
        node.rect.x = 12.0;

        let interactive = KucNodeFactory::new(&[], 320).viewer_node(&node);
        assert_eq!(UiDimension::Px(12), interactive.props().common.margin.left);

        let export = KucNodeFactory::new(&[], 320)
            .export_surface(true)
            .viewer_node(&node);
        assert_eq!(UiDimension::Px(0), export.props().common.margin.left);

        node.rect.x = 0.0;
        let zero_origin = KucNodeFactory::new(&[], 320).viewer_node(&node);
        assert_eq!(UiDimension::Px(0), zero_origin.props().common.margin.left);
    }
}

fn assert_text_role(
    factory: &KucNodeFactory<'_>,
    kind: ViewerNodeKind,
    role: &str,
    expected_label: &str,
) {
    let node = viewer_node(kind, expected_label);
    let ui_node = factory.viewer_node(&node);
    assert_eq!(role, ui_node.props().text.role);
    assert_eq!(expected_label, ui_node.props().label);
}

fn assert_html_text_role(
    factory: &KucNodeFactory<'_>,
    html_role: ViewerHtmlRole,
    text_role: &str,
    expected_label: &str,
) {
    assert_text_role(
        factory,
        ViewerNodeKind::Html { role: html_role },
        text_role,
        expected_label,
    );
}
