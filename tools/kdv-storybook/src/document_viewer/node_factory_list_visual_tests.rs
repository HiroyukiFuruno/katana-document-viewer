use super::KucNodeFactory;
use super::support::{theme_rgb, vertical_bounds_for_color_in_x_range, viewer_node};
use crate::test_assert::KucTestExpect;
use katana_document_viewer::{ViewerTextSpan, ViewerTextStyle};
use katana_ui_core::render_model::UiCursor;
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::{Canvas, UiTreeCanvasRenderer, UiTreeRenderArea};

#[test]
fn unordered_list_marker_uses_bullet_canvas_marker_without_dash_label() {
    let factory = KucNodeFactory::new(&[], 120);
    let node = viewer_node("- item");
    let ui_node = factory.viewer_node(&node);
    let marker = &ui_node.children()[0].children()[0];
    assert_eq!("  ", marker.props().label);
    super::support::assert_margin_left_px(marker, 0);
    assert!(
        !marker
            .props()
            .style_classes
            .iter()
            .any(|style_class| style_class.starts_with("kdv-list")),
        "{:#?}",
        marker.props().style_classes
    );
}

#[test]
fn list_node_renders_marker_center_aligned_with_body_text() {
    let theme = ThemeSnapshot::light();
    let text_color = theme_rgb(&theme, "text");
    let background = theme_rgb(&theme, "background");
    let mut canvas = Canvas::new(240, 60, background);
    let factory = KucNodeFactory::new(&[], 120);
    let node = viewer_node("- item");
    let ui_node = factory.viewer_node(&node);

    UiTreeCanvasRenderer::new(theme).render(
        &mut canvas,
        &ui_node,
        UiTreeRenderArea {
            x: 16,
            y: 0,
            width: 200,
            height: 60,
            scroll_y: 0.0,
        },
    );

    let marker_bounds = vertical_bounds_for_color_in_x_range(&canvas, text_color, 24, 38)
        .kuc_expect("KDV list marker should render through KUC canvas primitive");
    let body_bounds = vertical_bounds_for_color_in_x_range(&canvas, text_color, 52, 160)
        .kuc_expect("KDV list body should render through KUC text node");

    assert!(
        marker_bounds
            .center_twice()
            .abs_diff(body_bounds.center_twice())
            <= 4,
        "KDV list marker must align with body text ink center: marker={marker_bounds:?}, body={body_bounds:?}"
    );
}

#[test]
fn list_node_preserves_link_spans_as_kuc_host_targets() {
    let factory = KucNodeFactory::new(&[], 120);
    let mut node = viewer_node("- Normal link");
    node.spans = vec![
        ViewerTextSpan::plain("- "),
        ViewerTextSpan::linked(
            "Normal link",
            "https://github.com",
            ViewerTextStyle::default().link(),
        ),
    ];

    let ui_node = factory.viewer_node(&node);

    let body = &ui_node.children()[0].children()[1];
    assert_eq!("list", body.id().as_str());
    assert_eq!(UiCursor::Pointer, body.props().common.cursor);
    assert_eq!("https://github.com", body.props().text.spans[0].link_target);
}
