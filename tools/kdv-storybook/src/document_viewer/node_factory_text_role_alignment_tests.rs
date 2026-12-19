use super::super::node_factory_tests_support::viewer_node;
use super::KucNodeFactory;
use katana_document_viewer::{ViewerDiagramKind, ViewerHtmlRole, ViewerNodeKind};
use katana_ui_core::render_model::UiDimension;

#[test]
fn markdown_blocks_use_viewer_row_width_for_resize_and_hit_alignment() {
    let factory = KucNodeFactory::new(&[], 320);
    let body = factory.viewer_node(&viewer_node(ViewerNodeKind::Paragraph, "body"));
    let table = factory.viewer_node(&viewer_node(ViewerNodeKind::Table, "A | B\n1 | 2"));
    let mut rule_node = viewer_node(ViewerNodeKind::Rule, "");
    rule_node.rect.height = 34.0;
    let rule = factory.viewer_node(&rule_node);
    let diagram = factory.viewer_node(&viewer_node(
        ViewerNodeKind::Diagram {
            kind: ViewerDiagramKind::Mermaid,
        },
        "graph TD; A-->B",
    ));
    let centered = factory.viewer_node(&viewer_node(
        ViewerNodeKind::Html {
            role: ViewerHtmlRole::Centered,
        },
        "center",
    ));
    let right = factory.viewer_node(&viewer_node(
        ViewerNodeKind::Html {
            role: ViewerHtmlRole::Right,
        },
        "right",
    ));
    let left = factory.viewer_node(&viewer_node(
        ViewerNodeKind::Html {
            role: ViewerHtmlRole::Left,
        },
        "left",
    ));

    assert_eq!(UiDimension::Px(320), body.props().common.width);
    assert_eq!(UiDimension::Px(320), table.props().common.width);
    assert_eq!(UiDimension::Px(320), rule.props().common.width);
    assert_eq!(UiDimension::Px(320), diagram.props().common.width);
    assert_eq!(UiDimension::Px(320), centered.props().common.width);
    assert_eq!(UiDimension::Px(320), right.props().common.width);
    assert_eq!(UiDimension::Px(320), left.props().common.width);
}
