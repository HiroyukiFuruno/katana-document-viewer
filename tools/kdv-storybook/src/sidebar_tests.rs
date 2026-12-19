use super::{
    StorybookSidebar, StorybookSidebarBoundsRequest, StorybookSidebarRequest,
    StorybookSidebarScroll,
};
use crate::catalog::StorybookFixture;
use crate::preview::PreviewScene;
use crate::sidebar_settings_state::StorybookSettingsState;
use katana_document_viewer::{ViewerInteractionConfig, ViewerMode};
use katana_ui_core::atom::Text;
use katana_ui_core::molecule::SettingsListEvent;
use katana_ui_core::render_model::{UiNode, UiNodeKind, UiTree, UiTreeNodeKind};
use katana_ui_core::theme::ThemeSnapshot;
use std::path::PathBuf;

#[path = "sidebar_tests/state_tests.rs"]
mod state_tests;
#[path = "sidebar_tests/tree_tests.rs"]
mod tree_tests;
#[test]
fn sidebar_settings_section_state_collapses_display_fields() {
    let fixtures = vec![fixture("direct/sample.md")];
    let mut settings_state = StorybookSettingsState::default();
    settings_state.apply_events(&[SettingsListEvent::SectionCollapsed {
        section_id: "display".to_string(),
        collapsed: true,
    }]);

    let tree = render_sidebar_with_settings_state(
        &fixtures,
        0,
        None,
        StorybookSidebarScroll::default(),
        &settings_state,
    );

    assert!(contains_label(tree.root(), "Display"));
    assert!(!contains_label(tree.root(), "Dark"));
    assert!(contains_label(tree.root(), "Interaction"));
}

#[test]
fn sidebar_scroll_bounds_match_rendered_scroll_areas() {
    let fixtures = vec![
        fixture("katana/sample.md"),
        fixture("katana/drawio/basic/01-empty-mxfile.drawio"),
        fixture("katana/drawio/basic/02-standalone-mxgraphmodel.drawio"),
        fixture("katana/drawio/basic/03-basic-flow.drawio"),
    ];
    let scroll = StorybookSidebarScroll {
        tree_y: 48,
        settings_y: 24,
    };
    let rendered = render_sidebar(&fixtures, 0, None, scroll);
    let (tree, settings) = StorybookSidebar::scroll_bounds(StorybookSidebarBoundsRequest {
        fixtures: &fixtures,
        selected_index: 0,
        scene: None,
        dark: true,
        interaction: &ViewerInteractionConfig::default(),
        typography: Default::default(),
        file_tree_state: &Default::default(),
        settings_state: &Default::default(),
        height: 900,
        preview_width: 900,
        preview_height: 868,
        scroll,
    });
    let rendered_tree = &rendered.root().children()[0].props().scroll_area;
    let rendered_settings = &rendered.root().children()[1].props().scroll_area;

    assert_eq!(rendered_tree.offset_y as f32, tree.offset_y);
    assert_eq!(rendered_tree.viewport_height as f32, tree.viewport_height);
    assert_eq!(rendered_tree.content_height as f32, tree.content_height);
    assert_eq!(rendered_settings.offset_y as f32, settings.offset_y);
    assert_eq!(
        rendered_settings.viewport_height as f32,
        settings.viewport_height
    );
    assert_eq!(
        rendered_settings.content_height as f32,
        settings.content_height
    );
}

fn contains_select_value(node: &UiNode, value: &str) -> bool {
    if node.kind() == UiNodeKind::SelectBox && node.props().interaction.value == value {
        return true;
    }
    node.children()
        .iter()
        .any(|child| contains_select_value(child, value))
}

fn contains_input_value(node: &UiNode, value: &str) -> bool {
    if node.kind() == UiNodeKind::Input && node.props().interaction.value == value {
        return true;
    }
    node.children()
        .iter()
        .any(|child| contains_input_value(child, value))
}

fn contains_label(node: &UiNode, value: &str) -> bool {
    if node.props().label == value {
        return true;
    }
    node.children()
        .iter()
        .any(|child| contains_label(child, value))
}

fn fixture(label: &str) -> StorybookFixture {
    StorybookFixture {
        label: label.to_string(),
        path: PathBuf::from(label),
    }
}

fn render_sidebar(
    fixtures: &[StorybookFixture],
    selected_index: usize,
    scene: Option<&PreviewScene>,
    scroll: StorybookSidebarScroll,
) -> UiTree {
    render_sidebar_with_settings_state(
        fixtures,
        selected_index,
        scene,
        scroll,
        &StorybookSettingsState::default(),
    )
}

fn render_sidebar_with_settings_state(
    fixtures: &[StorybookFixture],
    selected_index: usize,
    scene: Option<&PreviewScene>,
    scroll: StorybookSidebarScroll,
    settings_state: &StorybookSettingsState,
) -> UiTree {
    StorybookSidebar::render(StorybookSidebarRequest {
        fixtures,
        selected_index,
        scene,
        dark: true,
        interaction: &ViewerInteractionConfig::default(),
        typography: Default::default(),
        file_tree_state: Default::default(),
        settings_state,
        width: 300,
        height: 900,
        preview_width: 900,
        preview_height: 868,
        scroll,
    })
}
