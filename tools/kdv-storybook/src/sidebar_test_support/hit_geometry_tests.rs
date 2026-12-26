use super::*;

pub(super) fn host_action_hit(
    root: &UiNode,
    width: usize,
    height: usize,
    dark: bool,
    accepts: impl Fn(&UiHostActionPlan) -> bool,
) -> Option<UiTreeHostActionHit> {
    host_action_hit_with_origin(root, width, height, 0, dark, accepts)
}

pub(super) fn host_action_hit_with_origin(
    root: &UiNode,
    width: usize,
    height: usize,
    origin_y: usize,
    dark: bool,
    accepts: impl Fn(&UiHostActionPlan) -> bool,
) -> Option<UiTreeHostActionHit> {
    let host = UiTreeStorybookHost::new(theme_for_test(dark));
    host.host_action_hits(
        root,
        SurfaceArea {
            x: 0,
            y: origin_y,
            width,
            height,
            scroll_y: 0.0,
        },
    )
    .into_iter()
    .find(|hit| accepts(&hit.action))
}

pub(super) fn theme_for_test(dark: bool) -> ThemeSnapshot {
    if dark {
        return ThemeSnapshot::dark();
    }
    ThemeSnapshot::light()
}

pub(super) fn file_tree_plan_matches(plan: &UiHostActionPlan, item_id: &str) -> bool {
    match FileTree::action_from_host_plan(plan) {
        Some(FileTreeAction::SelectFile { file_id }) => file_id == item_id,
        Some(FileTreeAction::ToggleDirectory { directory_id }) => directory_id == item_id,
        Some(FileTreeAction::FocusItem {
            item_id: focused_id,
        }) => focused_id == item_id,
        Some(FileTreeAction::None) | None => false,
    }
}

pub(super) fn sidebar_canvas_x_coordinate(local_value: f32) -> f32 {
    sidebar_content_x() as f32 + local_value
}

pub(super) fn sidebar_canvas_y_coordinate(local_value: f32) -> f32 {
    SIDEBAR_CONTENT_INSET as f32 + local_value
}
