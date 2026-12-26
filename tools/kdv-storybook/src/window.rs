use self::window_sidebar_frame_cache::{
    StorybookSidebarFrameCacheStore, StorybookSidebarInteractionSurfaceCache,
};
use self::window_types::{
    MAX_LOADED_ASSET_SCENES, StorybookDocumentInteractionSurfaceCache, StorybookFrameCache,
    StorybookLoadedAssetScene, StorybookPointerPosition, StorybookSceneRefreshMode,
    StorybookSidebarInteractionCache,
};
use crate::args::StorybookArgs;
use crate::catalog::FixtureCatalog;
use crate::frame::StorybookFrameRenderer;
use crate::mouse::StorybookMouseState;
use crate::mouse::task_context_menu::StorybookTaskContextMenu;
use crate::preview::{PreviewBuilder, PreviewScene};
use crate::sidebar::StorybookSidebarScroll;
use crate::sidebar_settings_state::StorybookSettingsState;
use crate::window_asset_job::{StorybookAssetJob, StorybookAssetJobKey};
use crate::window_host_event::StorybookHostEvent;
use katana_document_viewer::{
    DiagramViewportState, ViewerInteractionConfig, ViewerMode, ViewerSearchState, ViewerTaskState,
    ViewerTypographyConfig,
};
use katana_ui_core::molecule::FileTreeState;
use katana_ui_core::render_model::UiNodeId;
use std::collections::{BTreeMap, BTreeSet};
#[cfg(test)]
use std::time::{Duration, Instant};
type StorybookError = Box<dyn std::error::Error>;
pub struct StorybookWindow {
    args: StorybookArgs,
    catalog: FixtureCatalog,
    preview: PreviewBuilder,
    selected_index: usize,
    scroll_y: f32,
    preview_scroll_pixel_residual: f32,
    sidebar_scroll: StorybookSidebarScroll,
    file_tree_state: FileTreeState,
    settings_state: StorybookSettingsState,
    dark: bool,
    mode: ViewerMode,
    typography: ViewerTypographyConfig,
    search: ViewerSearchState,
    interaction: ViewerInteractionConfig,
    diagram_viewports: BTreeMap<String, DiagramViewportState>,
    image_viewports: BTreeMap<String, DiagramViewportState>,
    task_state_overrides: BTreeMap<String, ViewerTaskState>,
    copied_code_node_ids: BTreeSet<String>,
    scene: Option<PreviewScene>,
    hovered_node_id: Option<String>,
    hovered_action_node_id: Option<UiNodeId>,
    document_cursor: katana_ui_core::render_model::UiCursor,
    accordion_open_overrides: BTreeMap<String, bool>,
    frame_size: Option<(usize, usize)>,
    frame_cache: Option<StorybookFrameCache>,
    sidebar_frame_cache: StorybookSidebarFrameCacheStore,
    sidebar_interaction_surface_cache: Option<StorybookSidebarInteractionSurfaceCache>,
    document_interaction_surface_cache: Option<StorybookDocumentInteractionSurfaceCache>,
    #[cfg(test)]
    sidebar_frame_cache_misses: usize,
    #[cfg(test)]
    sidebar_interaction_surface_cache_misses: usize,
    scene_refresh: StorybookSceneRefreshMode,
    asset_job: Option<StorybookAssetJob>,
    deferred_asset_job: bool,
    loaded_asset_job_keys: Vec<StorybookAssetJobKey>,
    loaded_asset_scenes: Vec<StorybookLoadedAssetScene>,
    mouse: StorybookMouseState,
    pointer_position: Option<StorybookPointerPosition>,
    text_selection_start: Option<(usize, usize)>,
    text_selection_end: Option<(usize, usize)>,
    text_selection_active: bool,
    fullscreen_diagram_drag_previous: Option<(f32, f32)>,
    document_diagram_drag_previous: Option<(String, (f32, f32))>,
    sidebar_interaction_cache: Option<StorybookSidebarInteractionCache>,
    animation_phase: u16,
    last_command_label: String,
    host_events: Vec<StorybookHostEvent>,
    task_context_menu: Option<StorybookTaskContextMenu>,
}

#[path = "window_types.rs"]
mod window_types;

#[path = "window_headless.rs"]
mod window_headless;

#[path = "window_keyboard.rs"]
mod window_keyboard;

#[path = "window_loop.rs"]
mod window_loop;

#[path = "window_render.rs"]
mod window_render;

#[path = "window_scene.rs"]
mod window_scene;

#[path = "window_scene_scroll.rs"]
mod window_scene_scroll;

#[path = "window_sidebar_frame_cache.rs"]
mod window_sidebar_frame_cache;

#[path = "window_scroll.rs"]
mod window_scroll;

#[path = "window_accordion.rs"]
mod window_accordion;

#[path = "window_cursor.rs"]
mod window_cursor;

#[path = "window_diagram_gesture.rs"]
mod window_diagram_gesture;

#[path = "window_mouse.rs"]
mod window_mouse;

#[cfg(test)]
#[path = "window_mouse_source_tests.rs"]
mod window_mouse_source_tests;

#[cfg(test)]
#[path = "window_cursor_tests.rs"]
mod window_cursor_tests;

#[cfg(test)]
#[path = "window/interaction_matrix_support.rs"]
mod interaction_matrix_support;

#[cfg(test)]
#[path = "window/interaction_matrix_tests.rs"]
mod interaction_matrix_tests;

#[cfg(test)]
#[path = "window/accordion_window_tests.rs"]
mod accordion_window_tests;

#[cfg(test)]
#[path = "window/task_checkbox_component_tests.rs"]
mod task_checkbox_component_tests;

#[cfg(test)]
#[path = "window/emoji_component_tests.rs"]
mod emoji_component_tests;

#[cfg(test)]
#[path = "window/scroll_lazy_scene_tests.rs"]
mod scroll_lazy_scene_tests;

#[cfg(test)]
#[path = "window/scroll_bottom_window_tests.rs"]
mod scroll_bottom_window_tests;

#[cfg(test)]
#[path = "window/image_fixture_window_tests.rs"]
mod image_fixture_window_tests;

#[cfg(test)]
#[path = "window/diagram_asset_tests.rs"]
mod diagram_asset_tests;

#[cfg(test)]
#[path = "window/diagram_asset_scroll_tests.rs"]
mod diagram_asset_scroll_tests;

#[cfg(test)]
#[path = "window/asset_job_scope_tests.rs"]
mod asset_job_scope_tests;

#[cfg(test)]
#[path = "window/sidebar_row_contract_tests.rs"]
mod sidebar_row_contract_tests;

#[cfg(test)]
#[path = "window/sidebar_interaction_surface_cache_tests.rs"]
mod sidebar_interaction_surface_cache_tests;

#[path = "window_command.rs"]
mod window_command;

#[path = "window_clipboard_smoke.rs"]
mod window_clipboard_smoke;

#[cfg(test)]
#[path = "window_tests.rs"]
mod tests;

#[cfg(test)]
mod fixture_support;
mod lifecycle;
#[cfg(test)]
mod render_support;
#[cfg(test)]
mod scroll_support;
#[cfg(test)]
mod timing;
