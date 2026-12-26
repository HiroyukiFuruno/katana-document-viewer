use super::{
    BTreeMap, BTreeSet, FileTreeState, FixtureCatalog, PreviewBuilder, StorybookArgs,
    StorybookFrameRenderer, StorybookMouseState, StorybookSceneRefreshMode, StorybookSettingsState,
    StorybookSidebarFrameCacheStore, StorybookSidebarScroll, StorybookWindow,
    ViewerInteractionConfig, ViewerMode, ViewerSearchState, ViewerTypographyConfig,
};

impl StorybookWindow {
    pub fn new(args: StorybookArgs, catalog: FixtureCatalog, preview: PreviewBuilder) -> Self {
        StorybookFrameRenderer::prewarm();
        Self {
            args,
            catalog,
            preview,
            selected_index: 0,
            scroll_y: 0.0,
            preview_scroll_pixel_residual: 0.0,
            sidebar_scroll: StorybookSidebarScroll::default(),
            file_tree_state: FileTreeState::default(),
            settings_state: StorybookSettingsState::default(),
            dark: true,
            mode: ViewerMode::Document,
            typography: ViewerTypographyConfig::default(),
            search: ViewerSearchState::default(),
            interaction: ViewerInteractionConfig::default(),
            diagram_viewports: BTreeMap::new(),
            image_viewports: BTreeMap::new(),
            task_state_overrides: BTreeMap::new(),
            copied_code_node_ids: BTreeSet::new(),
            scene: None,
            hovered_node_id: None,
            hovered_action_node_id: None,
            document_cursor: katana_ui_core::render_model::UiCursor::Default,
            accordion_open_overrides: BTreeMap::new(),
            frame_size: None,
            frame_cache: None,
            sidebar_frame_cache: StorybookSidebarFrameCacheStore::default(),
            sidebar_interaction_surface_cache: None,
            document_interaction_surface_cache: None,
            #[cfg(test)]
            sidebar_frame_cache_misses: 0,
            #[cfg(test)]
            sidebar_interaction_surface_cache_misses: 0,
            scene_refresh: StorybookSceneRefreshMode::Lazy,
            asset_job: None,
            deferred_asset_job: false,
            loaded_asset_job_keys: Vec::new(),
            loaded_asset_scenes: Vec::new(),
            mouse: StorybookMouseState::default(),
            pointer_position: None,
            text_selection_start: None,
            text_selection_end: None,
            text_selection_active: false,
            fullscreen_diagram_drag_previous: None,
            document_diagram_drag_previous: None,
            sidebar_interaction_cache: None,
            animation_phase: 0,
            last_command_label: "none".to_string(),
            host_events: Vec::new(),
            task_context_menu: None,
        }
    }

    pub(super) fn reset_fixture_state(&mut self) {
        self.scroll_y = 0.0;
        self.search = ViewerSearchState::default();
        self.scene = None;
        self.hovered_node_id = None;
        self.hovered_action_node_id = None;
        self.frame_cache = None;
        self.sidebar_interaction_cache = None;
        self.sidebar_interaction_surface_cache = None;
        self.diagram_viewports.clear();
        self.image_viewports.clear();
        self.task_state_overrides.clear();
        self.copied_code_node_ids.clear();
        self.settings_state.clear_task_changes();
        self.accordion_open_overrides.clear();
        self.task_context_menu = None;
        self.scene_refresh = StorybookSceneRefreshMode::Lazy;
        self.asset_job = None;
        self.deferred_asset_job = false;
        self.loaded_asset_job_keys.clear();
        self.loaded_asset_scenes.clear();
        self.animation_phase = 0;
        self.host_events.clear();
        self.text_selection_start = None;
        self.text_selection_end = None;
        self.text_selection_active = false;
        self.fullscreen_diagram_drag_previous = None;
        self.document_diagram_drag_previous = None;
    }
}
