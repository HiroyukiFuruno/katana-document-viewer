use super::{
    FileTreeAction, SidebarHit, SidebarHitRequest, SidebarInteractionSurface, StorybookError,
    StorybookSettingsField, StorybookWindow,
};

impl StorybookWindow {
    pub(super) fn sidebar_file_point_for_window_smoke(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<(String, f32, f32), StorybookError> {
        let selected = self.catalog.fixtures[self.selected_index].label.clone();
        self.sidebar_interaction_surface_for_window_smoke(width, height)?
            .file_tree_canvas_point(|action| {
                matches!(action, FileTreeAction::SelectFile { file_id } if file_id != &selected)
            })
            .and_then(|(action, x, y)| match action {
                FileTreeAction::SelectFile { file_id } => Some((file_id, x, y)),
                _ => None,
            })
            .ok_or_else(|| "window sidebar screenshot smoke file action hit missing".into())
    }

    pub(super) fn sidebar_settings_field_point_for_window_smoke(
        &mut self,
        field: StorybookSettingsField,
        width: usize,
        height: usize,
    ) -> Result<(f32, f32), StorybookError> {
        self.sidebar_interaction_surface_for_window_smoke(width, height)?
            .settings_field_canvas_point(field.id())
            .ok_or_else(|| {
                format!(
                    "window sidebar screenshot smoke settings action hit missing: {}",
                    field.id()
                )
                .into()
            })
    }

    fn sidebar_interaction_surface_for_window_smoke(
        &self,
        width: usize,
        height: usize,
    ) -> Result<SidebarInteractionSurface, StorybookError> {
        Ok(SidebarHit::interaction_surface(&SidebarHitRequest {
            fixtures: &self.catalog.fixtures,
            selected_index: self.selected_index,
            scene: self.scene.as_ref(),
            dark: self.dark,
            interaction: &self.interaction,
            typography: self.typography,
            settings_state: self.settings_state.clone(),
            file_tree_state: self.file_tree_state.clone(),
            scroll: self.sidebar_scroll,
            width,
            height,
        }))
    }
}
