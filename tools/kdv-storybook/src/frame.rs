use crate::catalog::StorybookFixture;
use crate::mouse::task_context_menu::StorybookTaskContextMenu;
use crate::preview::PreviewScene;
use crate::sidebar::StorybookSidebarScroll;
use crate::sidebar_settings_state::StorybookSettingsState;
use katana_document_viewer::{ViewerInteractionConfig, ViewerTypographyConfig};
use katana_ui_core::molecule::FileTreeState;
use katana_ui_core::render_model::UiNodeId;

#[cfg(test)]
#[path = "frame_cache.rs"]
mod frame_cache;
#[path = "frame_geometry.rs"]
mod frame_geometry;
#[path = "frame_header.rs"]
mod frame_header;
#[path = "frame_menu.rs"]
mod frame_menu;
#[path = "frame_preview.rs"]
mod frame_preview;
#[path = "frame_render.rs"]
mod frame_render;
#[path = "frame_scroll.rs"]
mod frame_scroll;
#[path = "frame_sidebar.rs"]
mod frame_sidebar;
#[cfg(test)]
#[path = "frame_test_modules.rs"]
mod test_modules;

#[cfg(test)]
pub(crate) use frame_cache::cached_test_sidebar;
pub(crate) use frame_geometry::{fullscreen_area, preview_area};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreviewScrollRedraw {
    pub area_x: usize,
    pub area_y: usize,
    pub area_width: usize,
    pub content_height: usize,
    pub logical_delta_y: isize,
    pub band_y: usize,
    pub band_height: usize,
}

pub struct FrameRenderRequest<'a> {
    pub width: usize,
    pub height: usize,
    pub fixtures: &'a [StorybookFixture],
    pub selected_index: usize,
    pub scene: Option<&'a PreviewScene>,
    pub scroll_y: f32,
    pub sidebar_scroll: StorybookSidebarScroll,
    pub file_tree_state: FileTreeState,
    pub settings_state: &'a StorybookSettingsState,
    pub dark: bool,
    pub interaction: &'a ViewerInteractionConfig,
    pub typography: ViewerTypographyConfig,
    pub last_command_label: &'a str,
    pub task_context_menu: Option<&'a StorybookTaskContextMenu>,
    pub hovered_node_id: Option<&'a str>,
    pub hovered_action_node_id: Option<&'a UiNodeId>,
    pub animation_phase: u16,
}

pub struct StorybookFrameRenderer;
