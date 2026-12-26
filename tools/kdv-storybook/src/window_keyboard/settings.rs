use super::{
    Key, KeyRepeat, SettingsListAction, StorybookSettingsAction, StorybookSettingsField,
    StorybookSettingsRequest, StorybookWindow, Window, render_size_for_window_size,
};

impl StorybookWindow {
    pub(in crate::window) fn apply_settings_field(
        &mut self,
        field: StorybookSettingsField,
        width: usize,
        height: usize,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        StorybookSettingsAction::apply_field(
            field,
            StorybookSettingsRequest {
                scene: self.scene.as_ref(),
                dark: &mut self.dark,
                mode: &mut self.mode,
                interaction: &mut self.interaction,
                typography: &mut self.typography,
                settings_state: &mut self.settings_state,
                width,
                height,
            },
        )?;
        self.sidebar_interaction_cache = None;
        self.sidebar_interaction_surface_cache = None;
        match field {
            StorybookSettingsField::Dark | StorybookSettingsField::Theme => {
                self.invalidate_lazy_scene(true);
            }
            StorybookSettingsField::Mode | StorybookSettingsField::PreviewFontSize => {
                self.invalidate_lazy_scene(false);
            }
            StorybookSettingsField::Hover => {
                self.hovered_node_id = None;
            }
            StorybookSettingsField::Selection
            | StorybookSettingsField::ImageControls
            | StorybookSettingsField::DiagramControls
            | StorybookSettingsField::CodeControls => {
                self.invalidate_lazy_scene_preserving_asset_job();
            }
        }
        Ok(true)
    }

    pub(in crate::window) fn apply_settings_action(
        &mut self,
        action: SettingsListAction,
        width: usize,
        height: usize,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        let result = StorybookSettingsAction::apply_action(
            action,
            StorybookSettingsRequest {
                scene: self.scene.as_ref(),
                dark: &mut self.dark,
                mode: &mut self.mode,
                interaction: &mut self.interaction,
                typography: &mut self.typography,
                settings_state: &mut self.settings_state,
                width,
                height,
            },
        )?;
        if let Some(field) = result.field {
            self.sidebar_interaction_cache = None;
            self.sidebar_interaction_surface_cache = None;
            self.apply_settings_side_effect(field);
        } else {
            self.sidebar_frame_cache.clear();
            self.sidebar_interaction_cache = None;
            self.sidebar_interaction_surface_cache = None;
            self.last_command_label = "toggle-settings-section".to_string();
        }
        Ok(result.changed)
    }

    fn apply_settings_side_effect(&mut self, field: StorybookSettingsField) {
        match field {
            StorybookSettingsField::Dark | StorybookSettingsField::Theme => {
                self.invalidate_lazy_scene(true);
            }
            StorybookSettingsField::Mode | StorybookSettingsField::PreviewFontSize => {
                self.invalidate_lazy_scene(false);
            }
            StorybookSettingsField::Hover => {
                self.hovered_node_id = None;
            }
            StorybookSettingsField::Selection
            | StorybookSettingsField::ImageControls
            | StorybookSettingsField::DiagramControls
            | StorybookSettingsField::CodeControls => {
                self.invalidate_lazy_scene_preserving_asset_job();
            }
        }
    }

    pub(super) fn apply_settings_key(
        &mut self,
        window: &Window,
        key: Key,
        field: StorybookSettingsField,
    ) -> Result<bool, Box<dyn std::error::Error>> {
        if !window.is_key_pressed(key, KeyRepeat::No) {
            return Ok(false);
        }
        let (width, height) = render_size_for_window_size(window);
        self.apply_settings_field(field, width, height)
    }
}
