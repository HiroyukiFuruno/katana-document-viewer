use super::{
    FileTree, FileTreeAction, SettingsList, SettingsListAction, SidebarHitResult,
    SidebarInteraction, SidebarInteractionSurface, UiTreeHostActionHit, UiTreeSurfaceHost,
    file_tree_action_item_id, sidebar_canvas_x_coordinate, sidebar_canvas_y_coordinate,
    sidebar_content_contains, sidebar_content_local_x, sidebar_content_local_y,
};

impl SidebarInteractionSurface {
    pub(super) fn new(settings_list: SettingsList, hits: Vec<UiTreeHostActionHit>) -> Self {
        Self {
            settings_list,
            hits,
        }
    }

    pub(crate) fn interaction_at(&self, pointer_x: f32, pointer_y: f32) -> SidebarInteraction {
        let hits = UiTreeSurfaceHost::hits_at(&self.hits, pointer_x, pointer_y);
        let Some(hit) = hits.first() else {
            return SidebarInteraction::default();
        };
        if let Some(action) = FileTree::action_from_host_plan(&hit.action) {
            return SidebarInteraction {
                action: Some(SidebarHitResult::FileTree(action.clone())),
                cursor: UiTreeSurfaceHost::cursor_at(&self.hits, pointer_x, pointer_y),
                hovered_file_item_id: file_tree_action_item_id(&action),
                hovered_settings_node_id: None,
            };
        }
        if let Some(action) = self.settings_list.action_from_host_plan(&hit.action) {
            return SidebarInteraction {
                action: Some(SidebarHitResult::SettingsAction(action)),
                cursor: UiTreeSurfaceHost::cursor_at(&self.hits, pointer_x, pointer_y),
                hovered_file_item_id: None,
                hovered_settings_node_id: UiTreeSurfaceHost::hovered_action_node_id_at(
                    &self.hits, pointer_x, pointer_y,
                ),
            };
        }
        SidebarInteraction::default()
    }

    pub(crate) fn canvas_interaction_at(
        &self,
        pointer_x: f32,
        pointer_y: f32,
        height: usize,
    ) -> SidebarInteraction {
        if !sidebar_content_contains(pointer_x, pointer_y, height) {
            return SidebarInteraction::default();
        }
        let Some(local_x) = sidebar_content_local_x(pointer_x) else {
            return SidebarInteraction::default();
        };
        let Some(local_y) = sidebar_content_local_y(pointer_y, height) else {
            return SidebarInteraction::default();
        };
        self.interaction_at(local_x as f32, local_y as f32)
    }

    pub(crate) fn file_tree_canvas_point(
        &self,
        accepts: impl Fn(&FileTreeAction) -> bool,
    ) -> Option<(FileTreeAction, f32, f32)> {
        self.hits.iter().find_map(|hit| {
            let action = FileTree::action_from_host_plan(&hit.action)?;
            if !accepts(&action) {
                return None;
            }
            let (x, y) = hit.center_point();
            Some((
                action,
                sidebar_canvas_x_coordinate(x),
                sidebar_canvas_y_coordinate(y),
            ))
        })
    }

    pub(crate) fn settings_field_canvas_point(&self, field_id: &str) -> Option<(f32, f32)> {
        self.hits.iter().find_map(|hit| {
            let action = self.settings_list.action_from_host_plan(&hit.action)?;
            match action {
                SettingsListAction::UpdateField {
                    field_id: ref candidate,
                    ..
                } if candidate == field_id => {
                    let (x, y) = hit.center_point();
                    Some((
                        sidebar_canvas_x_coordinate(x),
                        sidebar_canvas_y_coordinate(y),
                    ))
                }
                _ => None,
            }
        })
    }
}
