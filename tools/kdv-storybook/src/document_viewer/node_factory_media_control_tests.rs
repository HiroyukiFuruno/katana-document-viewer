use super::media_control_tests_support as support;
use crate::document_viewer::KucDiagramControlResolver;
use crate::test_assert::KucTestExpect;
use katana_document_viewer::{
    DiagramViewportState, ViewerDiagramKind, ViewerMediaControlKind, ViewerNodeKind,
};
use katana_ui_core::render_model::{UiCursor, UiDimension, UiNodeId};
use katana_ui_core_storybook::{UiTreeHitRect, UiTreeNodeHit};
use std::collections::BTreeMap;
use support::{
    assert_absolute_overlay, assert_diagram_fullscreen_button, assert_diagram_gap,
    assert_diagram_grid_buttons, assert_diagram_spacer, assert_no_kdv_media_style_classes,
    diagram_controls_factory, viewer_node,
};

#[path = "node_factory_media_control_surface_tests.rs"]
mod surface_tests;

#[test]
fn diagram_controls_use_katana_controller_frame_without_style_contract() {
    let factory = diagram_controls_factory();
    let node = viewer_node(
        ViewerNodeKind::Diagram {
            kind: ViewerDiagramKind::Mermaid,
        },
        "graph TD",
    );

    let ui_node = factory.viewer_node(&node);
    assert_no_kdv_media_style_classes(&ui_node);

    let frame = &ui_node;
    assert_eq!(
        katana_ui_core::render_model::UiVisualRole::MediaFrame,
        frame.props().visual_role
    );
    let grid = &frame.children()[1];
    let top_controls = &frame.children()[2];

    assert_diagram_grid_buttons(grid);
    assert_absolute_overlay(grid, 0, 8, 8, 0);
    assert_absolute_overlay(top_controls, 8, 8, 0, 0);
    assert_eq!(1, top_controls.children().len());
    assert_diagram_fullscreen_button(&top_controls.children()[0]);
    assert_diagram_spacer(&grid.children()[0].children()[0]);
    assert_diagram_gap(&grid.children()[0].children()[1]);
}

#[test]
fn diagram_internal_control_resolves_to_kuc_owned_typed_action() {
    let factory = diagram_controls_factory();
    let node = viewer_node(
        ViewerNodeKind::Diagram {
            kind: ViewerDiagramKind::Mermaid,
        },
        "graph TD",
    );
    let ui_node = factory.viewer_node(&node);
    let grid = &ui_node.children()[1];
    let pan_up = &grid.children()[0].children()[2];
    assert!(
        !pan_up
            .props()
            .state_id
            .as_str()
            .starts_with("viewer-media-control:"),
        "internal diagram controls must not depend on host control state_id parsing"
    );

    let action = KucDiagramControlResolver::internal_action_for_node(
        &ui_node,
        &UiNodeId::new(pan_up.id().as_str()),
    )
    .kuc_expect("pan-up must resolve through KUC internal control contract");

    assert_eq!(ViewerMediaControlKind::Diagram, action.kind);
    assert_eq!("node", action.node_id);
    assert_eq!("pan-up", action.command);
}

#[test]
fn diagram_internal_control_hover_resolves_kuc_control_node_id() {
    let factory = diagram_controls_factory();
    let node = viewer_node(
        ViewerNodeKind::Diagram {
            kind: ViewerDiagramKind::Mermaid,
        },
        "graph TD",
    );
    let ui_node = factory.viewer_node(&node);
    let grid = &ui_node.children()[1];
    let pan_up = &grid.children()[0].children()[2];
    let pan_up_id = UiNodeId::new(pan_up.id().as_str());
    let hits = vec![
        UiTreeNodeHit {
            node_id: UiNodeId::new("media-frame"),
            semantic_node_id: None,
            rect: UiTreeHitRect {
                x: 0,
                y: 0,
                width: 80,
                height: 80,
            },
            cursor: UiCursor::Default,
        },
        UiTreeNodeHit {
            node_id: pan_up_id.clone(),
            semantic_node_id: Some(UiNodeId::new("viewer-diagram-node")),
            rect: UiTreeHitRect {
                x: 10,
                y: 10,
                width: 18,
                height: 18,
            },
            cursor: UiCursor::Pointer,
        },
    ];

    assert_eq!(
        Some(pan_up_id),
        KucDiagramControlResolver::internal_control_node_id_at(&ui_node, &hits, 12.0, 12.0)
    );
}

#[test]
fn diagram_fullscreen_control_stays_host_propagated_only() {
    let factory = diagram_controls_factory();
    let node = viewer_node(
        ViewerNodeKind::Diagram {
            kind: ViewerDiagramKind::Mermaid,
        },
        "graph TD",
    );
    let ui_node = factory.viewer_node(&node);
    let top_controls = &ui_node.children()[2];
    let fullscreen = &top_controls.children()[0];

    let action = KucDiagramControlResolver::internal_action_for_node(
        &ui_node,
        &UiNodeId::new(fullscreen.id().as_str()),
    );

    assert!(action.is_none());
}

#[test]
fn fullscreen_diagram_top_control_uses_katana_close_modal_contract() {
    let mut viewports = BTreeMap::new();
    viewports.insert(
        "node".to_string(),
        DiagramViewportState {
            fullscreen_open: true,
            ..DiagramViewportState::default()
        },
    );
    let factory = diagram_controls_factory().diagram_viewports(&viewports);
    let node = viewer_node(
        ViewerNodeKind::Diagram {
            kind: ViewerDiagramKind::Mermaid,
        },
        "graph TD",
    );
    let ui_node = factory.viewer_node(&node);
    let top_controls = &ui_node.children()[3];
    let close = &top_controls.children()[0];

    assert_absolute_overlay(top_controls, 20, 20, 0, 0);
    assert_eq!("fullscreen", close.props().interaction.value);
    assert_eq!(UiDimension::Px(32), close.props().common.width);
    assert_eq!(UiDimension::Px(32), close.props().common.height);
    assert_eq!("surface.close-modal", close.props().icon.role);
    assert_eq!("katana.ui.close_modal", close.props().icon.path_summary);
    assert!(
        close.props().icon.svg_source.contains(r#"x1="3" y1="3""#),
        "fullscreen close control must use KatanA close modal SVG source"
    );
    let action = KucDiagramControlResolver::internal_action_for_node(
        &ui_node,
        &UiNodeId::new(close.id().as_str()),
    );
    assert!(
        action.is_none(),
        "fullscreen close remains a host-propagated diagram fullscreen toggle"
    );
}
