use super::super::node_factory_tests_support::{has_style_class, viewer_node};
use super::KucNodeFactory;
use katana_document_viewer::{
    ViewerNodeKind, ViewerTableAlignment, ViewerTableCellProjection, ViewerTableProjection,
    ViewerTableRowProjection, ViewerTableVerticalAlignment,
};
use katana_ui_core::render_model::{UiDimension, UiNodeKind, UiTone};

#[test]
fn structured_table_list_and_rule_nodes_use_typed_components() {
    let table = viewer_node(ViewerNodeKind::Table, "flat source must not create cells");
    let projection = ViewerTableProjection {
        rows: vec![ViewerTableRowProjection {
            cells: vec![ViewerTableCellProjection {
                text: "A".to_string(),
                alignment: ViewerTableAlignment::Unspecified,
                vertical_alignment: ViewerTableVerticalAlignment::Center,
                row_span: 1,
                column_span: 1,
            }],
        }],
        column_count: 1,
    };
    let factory = KucNodeFactory::new(&[], 120).with_table_projection(&table.node_id.0, projection);

    assert_eq!(UiNodeKind::Row, factory.viewer_node(&table).kind());
    assert_eq!(
        UiNodeKind::Column,
        factory
            .viewer_node(&viewer_node(ViewerNodeKind::List, "- item"))
            .kind()
    );
    let mut rule_node = viewer_node(ViewerNodeKind::Rule, "");
    rule_node.rect.height = 34.0;
    let rule = factory.viewer_node(&rule_node);
    assert_eq!(UiNodeKind::Divider, rule.kind());
    assert!(!has_style_class(&rule, "kdv-document-rule"));
    assert_eq!(UiDimension::Px(120), rule.props().common.width);
    assert_eq!(UiDimension::Px(34), rule.props().common.height);
    assert_eq!(UiDimension::Px(0), rule.props().common.padding.top);
    assert!(rule.props().common.border.visible);
    assert_eq!(1, rule.props().common.border.width_px);
}

#[test]
fn export_rule_node_preserves_two_pixel_border() {
    let factory = KucNodeFactory::new(&[], 120).export_surface(true);
    let rule = factory.viewer_node(&viewer_node(ViewerNodeKind::Rule, ""));
    assert_eq!(2, rule.props().common.border.width_px);
}

#[test]
fn rule_node_uses_typed_line_offset_hint() {
    let factory = KucNodeFactory::new(&[], 120);
    let mut rule_node = viewer_node(ViewerNodeKind::Rule, "");
    rule_node.rect.height = 34.0;
    rule_node.rule_line_offset_px = 9;
    let rule = factory.viewer_node(&rule_node);
    assert_eq!(UiNodeKind::Divider, rule.kind());
    assert_eq!(UiDimension::Px(9), rule.props().common.padding.top);
}

#[test]
fn text_roles_cover_alert_and_footnote_nodes() {
    let factory = KucNodeFactory::new(&[], 120);
    let footnote = factory.viewer_node(&viewer_node(
        ViewerNodeKind::FootnoteDefinition {
            label: "note".to_string(),
        },
        "note. body ↩",
    ));
    assert_eq!(UiNodeKind::Row, footnote.kind());
    assert_eq!("list-marker", footnote.children()[0].props().text.role);
    assert_eq!("footnote", footnote.children()[1].props().text.role);
    assert_eq!("body ↩", footnote.children()[1].props().label);
    let alert = factory.viewer_node(&viewer_node(
        ViewerNodeKind::Alert {
            label: "TIP".to_string(),
        },
        "TIP: body",
    ));
    assert_eq!("alert", alert.props().text.role);
    assert_eq!("Tip\nbody", alert.props().label);
    assert!(!has_style_class(&alert, "kdv-alert-tip"));
    assert_eq!(UiTone::Success, alert.props().severity);
    assert_eq!("alert-tip", alert.props().common.border.color_token);
}

#[test]
fn alert_nodes_normalize_gfm_kind_labels() {
    let factory = KucNodeFactory::new(&[], 120);
    assert_alert_contract(
        &factory,
        "note",
        "note: body",
        "Note\nbody",
        "alert-note",
        UiTone::Accent,
    );
    assert_alert_contract(
        &factory,
        "tip",
        "TIP: body",
        "Tip\nbody",
        "alert-tip",
        UiTone::Success,
    );
    assert_alert_contract(
        &factory,
        "important",
        "important: body",
        "Important\nbody",
        "alert-important",
        UiTone::Accent,
    );
    assert_alert_contract(
        &factory,
        "warning",
        "Warning: body",
        "Warning\nbody",
        "alert-warning",
        UiTone::Warning,
    );
    assert_alert_contract(
        &factory,
        "caution",
        "CAUTION: body",
        "Caution\nbody",
        "alert-caution",
        UiTone::Danger,
    );
}

fn assert_alert_contract(
    factory: &KucNodeFactory<'_>,
    kind: &str,
    text: &str,
    expected_label: &str,
    expected_color: &str,
    expected_tone: UiTone,
) {
    let alert = factory.viewer_node(&viewer_node(
        ViewerNodeKind::Alert {
            label: kind.to_string(),
        },
        text,
    ));
    assert_eq!("alert", alert.props().text.role);
    assert_eq!(expected_label, alert.props().label);
    assert_eq!(expected_color, alert.props().common.border.color_token);
    assert_eq!(expected_tone, alert.props().severity);
}
