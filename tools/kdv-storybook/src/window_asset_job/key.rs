use super::{
    BTreeMap, DiagramViewportState, ViewerMode, ViewerSearchState, ViewerTaskState,
    ViewerTypographyConfig, ViewerViewport,
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorybookAssetJobKey {
    fixture_label: String,
    dark: bool,
    mode: ViewerMode,
    preview_font_size: u16,
    search_query: String,
    search_current_index: Option<usize>,
    diagram_viewport_key: String,
    image_viewport_key: String,
    task_state_key: String,
    accordion_state_key: String,
    viewport_width: u32,
    viewport_height: u32,
}

impl StorybookAssetJobKey {
    #[must_use]
    pub fn new(input: StorybookAssetJobKeyInput<'_>) -> Self {
        Self {
            fixture_label: input.fixture_label,
            dark: input.dark,
            mode: input.mode,
            preview_font_size: input.typography.preview_font_size,
            search_query: input.search.query.clone(),
            search_current_index: input.search.current_index,
            diagram_viewport_key: Self::diagram_viewport_key(input.diagram_viewports),
            image_viewport_key: Self::diagram_viewport_key(input.image_viewports),
            task_state_key: Self::task_state_key(input.task_state_overrides),
            accordion_state_key: Self::accordion_state_key(input.accordion_open_overrides),
            viewport_width: input.viewport.width.round().max(0.0) as u32,
            viewport_height: input.viewport.height.round().max(0.0) as u32,
        }
    }

    fn accordion_state_key(accordion_open_overrides: &BTreeMap<String, bool>) -> String {
        accordion_open_overrides
            .iter()
            .map(|(node_id, open)| format!("{node_id}={open}"))
            .collect::<Vec<_>>()
            .join(";")
    }

    fn diagram_viewport_key(viewports: &BTreeMap<String, DiagramViewportState>) -> String {
        viewports
            .iter()
            .map(|(node_id, state)| {
                format!(
                    "{}:zoom={}:pan={},{}:fullscreen={}:help={}",
                    node_id,
                    state.zoom.to_bits(),
                    state.pan.x.to_bits(),
                    state.pan.y.to_bits(),
                    state.fullscreen_open,
                    state.help_requested
                )
            })
            .collect::<Vec<_>>()
            .join(";")
    }

    fn task_state_key(task_state_overrides: &BTreeMap<String, ViewerTaskState>) -> String {
        task_state_overrides
            .iter()
            .map(|(node_id, state)| format!("{node_id}={}", state.marker()))
            .collect::<Vec<_>>()
            .join(";")
    }
}

pub struct StorybookAssetJobKeyInput<'a> {
    pub fixture_label: String,
    pub dark: bool,
    pub mode: ViewerMode,
    pub typography: ViewerTypographyConfig,
    pub search: &'a ViewerSearchState,
    pub diagram_viewports: &'a BTreeMap<String, DiagramViewportState>,
    pub image_viewports: &'a BTreeMap<String, DiagramViewportState>,
    pub task_state_overrides: &'a BTreeMap<String, ViewerTaskState>,
    pub accordion_open_overrides: &'a BTreeMap<String, bool>,
    pub viewport: ViewerViewport,
}
