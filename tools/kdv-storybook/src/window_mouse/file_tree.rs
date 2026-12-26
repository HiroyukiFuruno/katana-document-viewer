use super::{FileTreeAction, SidebarHitResult, StorybookWindow};

impl StorybookWindow {
    pub(in crate::window) fn apply_sidebar_hit(
        &mut self,
        hit: SidebarHitResult,
        width: usize,
        height: usize,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        match hit {
            SidebarHitResult::FileTree(action) => {
                self.apply_file_tree_action(action, width, height)
            }
            SidebarHitResult::SettingsAction(action) => {
                self.apply_settings_action(action, width, height)
            }
        }
    }

    fn apply_file_tree_action(
        &mut self,
        action: FileTreeAction,
        width: usize,
        height: usize,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        match action {
            FileTreeAction::SelectFile { file_id } => {
                if !self.select_fixture_by_id(&file_id) {
                    return Ok(false);
                }
                if self.catalog.fixtures[self.selected_index].path.is_file() {
                    self.update_scene_deferred_asset_job(width, height)?;
                }
                Ok(true)
            }
            FileTreeAction::ToggleDirectory { directory_id } => {
                self.file_tree_state.toggle_directory(directory_id);
                self.sidebar_interaction_cache = None;
                self.sidebar_interaction_surface_cache = None;
                self.last_command_label = "toggle-directory".to_string();
                Ok(true)
            }
            FileTreeAction::FocusItem { item_id } => {
                self.sidebar_interaction_cache = None;
                self.sidebar_interaction_surface_cache = None;
                self.last_command_label = format!("focus:{item_id}");
                Ok(true)
            }
            FileTreeAction::None => Ok(false),
        }
    }

    fn select_fixture(&mut self, index: usize) {
        if self.selected_index == index {
            return;
        }
        self.selected_index = index;
        self.reset_fixture_state();
        self.last_command_label = "select-file".to_string();
    }

    fn select_fixture_by_id(&mut self, file_id: &str) -> bool {
        let Some(index) = self
            .catalog
            .fixtures
            .iter()
            .position(|fixture| fixture.label == file_id)
        else {
            return false;
        };
        self.select_fixture(index);
        true
    }
}
