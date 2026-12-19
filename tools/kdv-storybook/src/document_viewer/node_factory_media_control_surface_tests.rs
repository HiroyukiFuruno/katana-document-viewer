use super::super::media_control_tests_support as support;
use crate::test_assert::KucTestExpect;
use katana_document_viewer::{
    DiagramViewportState, ViewerDiagramKind, ViewerMediaControlAction, ViewerMediaControlKind,
    ViewerNodeKind,
};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::{UiTreeRenderArea, UiTreeSurfaceHost};

#[test]
fn fullscreen_diagram_backdrop_exposes_full_viewport_close_action() {
    let mut viewports = std::collections::BTreeMap::new();
    viewports.insert(
        "node".to_string(),
        DiagramViewportState {
            fullscreen_open: true,
            ..DiagramViewportState::default()
        },
    );
    let factory = support::diagram_controls_factory()
        .diagram_viewports(&viewports)
        .fullscreen_viewport_size(640, 360);
    let node = support::viewer_node(
        ViewerNodeKind::Diagram {
            kind: ViewerDiagramKind::Mermaid,
        },
        "graph TD",
    );
    let ui_node = factory.viewer_node(&node);
    let action_id =
        ViewerMediaControlAction::host_action_id_for(ViewerMediaControlKind::Diagram, "fullscreen");
    let hits = UiTreeSurfaceHost::new(ThemeSnapshot::dark()).host_action_hits(
        &ui_node,
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: 640,
            height: 360,
            scroll_y: 0.0,
        },
    );
    let fullscreen_hits = hits
        .iter()
        .filter(|hit| hit.action.action_id == action_id)
        .collect::<Vec<_>>();
    assert_eq!(2, fullscreen_hits.len());
    let backdrop = fullscreen_hits
        .iter()
        .max_by_key(|hit| hit.rect.area())
        .kuc_expect("fullscreen backdrop hit");
    assert_eq!(
        (0, 0, 640, 360),
        (
            backdrop.rect.x,
            backdrop.rect.y,
            backdrop.rect.width,
            backdrop.rect.height
        )
    );
    let close = fullscreen_hits
        .iter()
        .min_by_key(|hit| hit.rect.area())
        .kuc_expect("fullscreen close hit");
    assert_eq!(
        (32, 32, 588, 20),
        (
            close.rect.width,
            close.rect.height,
            close.rect.x,
            close.rect.y
        )
    );
}

#[test]
fn image_controls_scope_each_button_to_viewer_node_action() {
    let factory = support::image_controls_factory();
    let ui_node = factory.viewer_node(&support::viewer_node(ViewerNodeKind::Image, "image"));
    support::assert_no_kdv_media_style_classes(&ui_node);
    assert_eq!(
        katana_ui_core::render_model::UiVisualRole::MediaFrame,
        ui_node.props().visual_role
    );
    let grid = &ui_node.children()[1];
    let top_controls = &ui_node.children()[2];
    support::assert_absolute_overlay(grid, 0, 8, 8, 0);
    support::assert_absolute_overlay(top_controls, 8, 8, 0, 0);
    for (node, value) in [
        (&top_controls.children()[0], "open"),
        (&top_controls.children()[2], "copy"),
        (&top_controls.children()[4], "reveal-in-os"),
        (&grid.children()[0].children()[2], "zoom-in"),
        (&grid.children()[1].children()[2], "fit"),
        (&grid.children()[2].children()[2], "zoom-out"),
    ] {
        support::assert_image_button(node, value);
    }
}

#[test]
fn math_node_has_no_diagram_or_image_viewer_control_action() {
    let factory = support::math_controls_factory();
    let ui_node = factory.viewer_node(&support::viewer_node(ViewerNodeKind::Math, "math"));
    let mut actions: Vec<String> = Vec::new();
    support::collect_host_actions(&ui_node, &mut actions);
    assert!(
        !actions
            .iter()
            .filter_map(|action| { ViewerMediaControlAction::from_host_action(action, "node") })
            .any(|action| matches!(
                action.kind,
                ViewerMediaControlKind::Diagram | ViewerMediaControlKind::Image
            ))
    );
}
