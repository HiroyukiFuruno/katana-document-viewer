use super::super::node_factory_tests_support::viewer_node;
use super::KucNodeFactory;
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{ViewerNodeKind, ViewerTypographyConfig};
use katana_ui_core::render_model::{UiDimension, UiNodeKind};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::UiTreeRenderArea;

#[test]
fn measured_single_row_fit_respects_viewport_and_preserves_rich_wrap()
-> Result<(), Box<dyn std::error::Error>> {
    use katana_document_viewer::{ViewerTextSpan, ViewerTextStyle};
    use katana_ui_core::render_model::UiTextWrapMode;

    let typography = ViewerTypographyConfig::default();
    let metrics = KucThemeBridge::viewer_node_plan_metrics(typography)?;
    let text = "Plain paragraph text can only use no-wrap when it fits.";
    let advance = KucThemeBridge::measure_body_advance(text, typography)?;
    let wide = advance.ceil() as u32 + 4;
    let narrow = advance.floor() as u32 - 4;
    let make_factory = |width| {
        KucNodeFactory::new(&[], width)
            .typography(typography)
            .viewer_node_plan_metrics(Some(metrics))
            .measured_body_line_height(metrics.body_row_height())
    };
    let mut node = viewer_node(ViewerNodeKind::Paragraph, text);
    node.rect.width = wide as f32;
    node.rect.height = metrics.body_row_height() * 2.0;
    node.spans = vec![ViewerTextSpan::plain(text)];
    let wide_node = make_factory(wide).viewer_node(&node);
    if cfg!(any(target_os = "linux", target_os = "windows")) {
        assert_eq!(UiTextWrapMode::NoWrap, wide_node.props().text.wrap);
        assert_eq!(
            UiDimension::Px(metrics.body_row_height().ceil() as u16),
            wide_node.props().common.height
        );
    } else {
        assert_eq!(UiTextWrapMode::Wrap, wide_node.props().text.wrap);
    }
    assert_eq!(node.node_id.0, wide_node.props().common.semantic_node_id);
    assert_eq!(
        UiTextWrapMode::Wrap,
        make_factory(narrow).viewer_node(&node).props().text.wrap
    );
    node.spans = vec![ViewerTextSpan::linked(
        text,
        "https://example.com",
        ViewerTextStyle::default().link(),
    )];
    let linked_node = make_factory(wide).viewer_node(&node);
    assert_eq!(UiTextWrapMode::Wrap, linked_node.props().text.wrap);
    assert_eq!(
        "https://example.com",
        linked_node.props().text.spans[0].link_target
    );
    Ok(())
}

#[test]
fn interactive_paragraph_uses_planned_line_count_with_kuc_body_baseline()
-> Result<(), Box<dyn std::error::Error>> {
    let factory = KucNodeFactory::new(&[], 120).typography(ViewerTypographyConfig {
        preview_font_size: 14,
    });
    let mut node = viewer_node(ViewerNodeKind::Paragraph, "Two source lines");
    node.rect.height = 46.0;

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiNodeKind::Text, ui_node.kind());
    assert_eq!(UiDimension::Px(42), ui_node.props().common.height);
    assert_eq!(UiDimension::Px(120), ui_node.props().common.width);
    let hit = KucThemeBridge::document_host(
        ThemeSnapshot::light(),
        ViewerTypographyConfig {
            preview_font_size: 14,
        },
    )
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
    .find(|hit| hit.node_id.as_str() == node.node_id.0)
    .ok_or("interactive paragraph row must expose its semantic node hit")?;
    assert_eq!(42, hit.rect.height);
    Ok::<(), Box<dyn std::error::Error>>(())
}
#[test]
fn heading_hit_rect_uses_the_same_measured_row_as_the_planner()
-> Result<(), Box<dyn std::error::Error>> {
    let typography = ViewerTypographyConfig {
        preview_font_size: 14,
    };
    let metrics = KucThemeBridge::viewer_node_plan_metrics(typography)?;
    let mut node = viewer_node(ViewerNodeKind::Heading { level: 2 }, "Measured heading");
    node.rect.height = metrics.heading_row_height(2);
    let ui_node = KucNodeFactory::new(&[], 400)
        .typography(typography)
        .viewer_node(&node);

    let hit = KucThemeBridge::try_document_host(ThemeSnapshot::light(), typography)?
        .document_node_hits(
            &ui_node,
            UiTreeRenderArea {
                x: 0,
                y: 0,
                width: 400,
                height: node.rect.height.ceil() as usize,
                scroll_y: 0.0,
            },
        )
        .into_iter()
        .find(|hit| hit.node_id.as_str() == node.node_id.0)
        .ok_or("measured heading must expose its semantic node hit")?;

    assert_eq!(node.rect.height.ceil() as usize, hit.rect.height);
    Ok(())
}
#[test]
fn interactive_soft_merged_source_uses_planned_height_not_source_row_count() {
    let factory = KucNodeFactory::new(&[], 120).typography(ViewerTypographyConfig {
        preview_font_size: 14,
    });
    let mut node = viewer_node(ViewerNodeKind::Paragraph, "Soft-merged source rows");
    node.rect.height = 23.0;
    node.source.line_column_range.end.line = 3;

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiDimension::Px(21), ui_node.props().common.height);
}
#[test]
fn interactive_paragraph_uses_base_typography_source_line_height() {
    let factory = KucNodeFactory::new(&[], 120).typography(ViewerTypographyConfig {
        preview_font_size: 24,
    });
    let mut node = viewer_node(ViewerNodeKind::Paragraph, "Two source lines");
    node.rect.height = 92.0;

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiDimension::Px(72), ui_node.props().common.height);
}
#[test]
fn export_text_height_comes_from_viewer_rect() {
    let factory = KucNodeFactory::new(&[], 120).export_surface(true);
    let node = viewer_node(ViewerNodeKind::Paragraph, "Body");

    let ui_node = factory.viewer_node(&node);

    assert_eq!(UiDimension::Px(32), ui_node.props().common.height);
    assert_eq!(UiDimension::Px(120), ui_node.props().common.width);
}
#[test]
fn viewer_text_node_exposes_stable_id_for_host_hover() {
    let factory = KucNodeFactory::new(&[], 120);
    let node = viewer_node(ViewerNodeKind::Paragraph, "Body");

    let ui_node = factory.viewer_node(&node);

    assert_eq!(node.node_id.0, ui_node.id().as_str());
    assert_eq!(node.node_id.0, ui_node.props().state_id.as_str());
}
