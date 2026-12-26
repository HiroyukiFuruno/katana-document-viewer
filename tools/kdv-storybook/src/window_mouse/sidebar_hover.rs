use super::{StorybookWindow, UiNodeId};

impl StorybookWindow {
    #[cfg(test)]
    pub(in crate::window) fn update_sidebar_tree_hover_for_canvas_point(
        &mut self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
    ) -> bool {
        self.update_sidebar_hover(Some((x, y)), width, height)
    }

    #[cfg(test)]
    pub(in crate::window) fn update_sidebar_settings_hover_for_canvas_point(
        &mut self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
    ) -> bool {
        self.update_sidebar_hover(Some((x, y)), width, height)
    }

    pub(in crate::window) fn update_sidebar_hover(
        &mut self,
        pointer: Option<(f32, f32)>,
        width: usize,
        height: usize,
    ) -> bool {
        let interaction = pointer
            .map(|(x, y)| self.cache_sidebar_interaction_for_canvas_point(x, y, width, height))
            .unwrap_or_default();
        let tree_hover_changed =
            self.update_sidebar_tree_hover_state(interaction.hovered_file_item_id);
        let settings_hover_changed =
            self.update_sidebar_settings_hover_state(interaction.hovered_settings_node_id);
        let changed = tree_hover_changed || settings_hover_changed;
        if changed {
            self.sidebar_frame_cache.clear();
        }
        changed
    }

    fn update_sidebar_tree_hover_state(&mut self, next: Option<String>) -> bool {
        if self.file_tree_state.hovered_item_id() == next.as_deref() {
            return false;
        }
        self.file_tree_state.set_hovered_item(next);
        true
    }

    fn update_sidebar_settings_hover_state(&mut self, next: Option<UiNodeId>) -> bool {
        self.settings_state.set_hovered_node_id(next)
    }
}
