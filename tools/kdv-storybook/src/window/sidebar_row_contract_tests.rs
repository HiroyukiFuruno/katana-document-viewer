use super::super::StorybookWindow;
use super::interaction_matrix_support::storybook_with_catalog;
use crate::layout::{
    SIDEBAR_CONTENT_INSET, sidebar_content_height, sidebar_content_width, sidebar_content_x,
};
use crate::mouse::mouse_test_support::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::mouse::{StorybookMouseButton, StorybookPointer};
use crate::sidebar::{StorybookSidebar, StorybookSidebarRequest};
use crate::sidebar_test_support::StorybookFileTreeItemPointRequest;
use katana_ui_core::molecule::TreeView;
use katana_ui_core::render_model::{UiCursor, UiNode, UiNodeKind, UiTreeNodeKind};
use katana_ui_core_storybook::StorybookPresentation;

const SIDEBAR_TREE_HOVER_BACKGROUND: u32 = 0x243041;
const SIDEBAR_TREE_SELECTION: u32 = 0x264f78;

fn visible_tree_row(
    storybook: &StorybookWindow,
    kind: UiTreeNodeKind,
    excluded_id: Option<&str>,
) -> Result<RenderedTreeRow, Box<dyn std::error::Error>> {
    let sidebar = StorybookSidebar::render(StorybookSidebarRequest {
        fixtures: &storybook.catalog.fixtures,
        selected_index: storybook.selected_index,
        scene: storybook.scene.as_ref(),
        dark: storybook.dark,
        interaction: &storybook.interaction,
        typography: storybook.typography,
        file_tree_state: storybook.file_tree_state.clone(),
        settings_state: &storybook.settings_state,
        width: sidebar_content_width(),
        height: sidebar_content_height(WINDOW_HEIGHT),
        preview_width: WINDOW_WIDTH,
        preview_height: WINDOW_HEIGHT,
        scroll: storybook.sidebar_scroll,
    });
    let tree = find_tree_view(sidebar.root()).ok_or("KUC TreeView missing")?;
    let label_rows = usize::from(!tree.props().label.trim().is_empty());
    for (index, node) in tree.props().tree.nodes.iter().enumerate() {
        if node.kind != kind || excluded_id.is_some_and(|id| id == node.id) {
            continue;
        }
        let center_y = row_center_y(index + label_rows, storybook.sidebar_scroll.tree_y);
        if center_y >= SIDEBAR_CONTENT_INSET as f32
            && center_y < (SIDEBAR_CONTENT_INSET + sidebar_content_height(WINDOW_HEIGHT) / 2) as f32
        {
            return Ok(RenderedTreeRow {
                id: node.id.clone(),
                center_y,
            });
        }
    }
    Err("visible KUC tree row missing".into())
}

fn visible_tree_node_count(
    storybook: &StorybookWindow,
) -> Result<usize, Box<dyn std::error::Error>> {
    let sidebar = StorybookSidebar::render(StorybookSidebarRequest {
        fixtures: &storybook.catalog.fixtures,
        selected_index: storybook.selected_index,
        scene: storybook.scene.as_ref(),
        dark: storybook.dark,
        interaction: &storybook.interaction,
        typography: storybook.typography,
        file_tree_state: storybook.file_tree_state.clone(),
        settings_state: &storybook.settings_state,
        width: sidebar_content_width(),
        height: sidebar_content_height(WINDOW_HEIGHT),
        preview_width: WINDOW_WIDTH,
        preview_height: WINDOW_HEIGHT,
        scroll: storybook.sidebar_scroll,
    });
    let tree = find_tree_view(sidebar.root()).ok_or("KUC TreeView missing")?;
    Ok(tree.props().tree.nodes.len())
}

fn visible_fixture_ids(
    storybook: &StorybookWindow,
    limit: usize,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let selected = storybook.catalog.fixtures[storybook.selected_index]
        .label
        .as_str();
    let visible = storybook
        .catalog
        .fixtures
        .iter()
        .filter(|fixture| fixture.label != selected)
        .filter_map(|fixture| {
            file_tree_item_canvas_point(storybook, &fixture.label)
                .ok()
                .map(|_| fixture.label.clone())
        })
        .take(limit)
        .collect::<Vec<_>>();
    Ok(visible)
}

fn file_tree_item_canvas_point(
    storybook: &StorybookWindow,
    item_id: &str,
) -> Result<(f32, f32), Box<dyn std::error::Error>> {
    let point =
        StorybookSidebar::fixture_canvas_point_for_item_id(StorybookFileTreeItemPointRequest {
            fixtures: &storybook.catalog.fixtures,
            selected_index: storybook.selected_index,
            state: &storybook.file_tree_state,
            item_id,
            height: sidebar_content_height(WINDOW_HEIGHT),
            scroll: storybook.sidebar_scroll,
        })
        .ok_or_else(|| format!("visible FileTree action missing: {item_id}"))?;
    Ok((point.x, point.y))
}

fn row_center_y(row_index: usize, scroll_y: u32) -> f32 {
    let row_height = TreeView::row_height() as f32;
    SIDEBAR_CONTENT_INSET as f32 + row_index as f32 * row_height + row_height / 2.0
        - scroll_y as f32
}

fn tree_row_x() -> f32 {
    sidebar_content_x() as f32 + 24.0
}

fn find_tree_view(node: &UiNode) -> Option<&UiNode> {
    if node.kind() == UiNodeKind::TreeView {
        return Some(node);
    }
    node.children().iter().find_map(find_tree_view)
}

fn color_count(canvas: &crate::canvas::Canvas, color: u32) -> usize {
    canvas
        .pixels()
        .iter()
        .filter(|pixel| **pixel == color)
        .count()
}

fn pixel_diff_count(left: &crate::canvas::Canvas, right: &crate::canvas::Canvas) -> usize {
    left.pixels()
        .iter()
        .zip(right.pixels().iter())
        .filter(|(left, right)| left != right)
        .count()
}

struct RenderedTreeRow {
    id: String,
    center_y: f32,
}

#[path = "sidebar_row_contract_tests/presented_selection.rs"]
mod presented_selection;
#[path = "sidebar_row_contract_tests/row_hit.rs"]
mod row_hit;
