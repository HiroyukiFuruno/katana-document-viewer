use super::{
    BTreeMap, BTreeSet, DiagramViewportState, KucArtifactIndex, KucMediaControlIconSet,
    KucNodeFactory, KucThemeBridge, RefCell, RgbaChannels, ViewerInteractionConfig,
    ViewerNodePlanMetrics, ViewerTableProjection, ViewerTableRowMetrics, ViewerTaskState,
    ViewerTypographyConfig,
};
use katana_document_viewer::Artifact;

impl<'a> KucNodeFactory<'a> {
    pub(crate) fn new(artifacts: &'a [Artifact], max_media_width: u32) -> Self {
        Self {
            artifacts: KucArtifactIndex::new(artifacts),
            content_width: max_media_width,
            max_media_width,
            interaction: ViewerInteractionConfig {
                hover_highlight_enabled: false,
                selection_enabled: false,
                image_controls_enabled: false,
                diagram_controls_enabled: false,
                code_controls_enabled: false,
            },
            diagram_viewports: None,
            image_viewports: None,
            task_state_overrides: None,
            hovered_node_id: None,
            accordion_open_overrides: None,
            copied_code_node_ids: None,
            media_control_icons: KucMediaControlIconSet::katana_default(),
            typography: ViewerTypographyConfig::default(),
            viewer_node_plan_metrics: None,
            list_host: None,
            body_line_height: KucThemeBridge::body_line_height(ViewerTypographyConfig::default()),
            plain_fit_by_id: RefCell::new(BTreeMap::new()),
            measurement_error: RefCell::new(None),
            export_surface: false,
            viewer_background: None,
            table_backgrounds: [None, None],
            fullscreen_viewport_width: None,
            fullscreen_viewport_height: None,
            table_projections: BTreeMap::new(),
            table_row_metrics: BTreeMap::new(),
        }
    }

    pub(crate) fn table_backgrounds(
        mut self,
        header: Option<RgbaChannels>,
        even: Option<RgbaChannels>,
    ) -> Self {
        self.table_backgrounds = [header, even].map(|color| {
            color.and_then(|[red, green, blue, alpha]| {
                (alpha != 0).then(|| format!("#{red:02x}{green:02x}{blue:02x}"))
            })
        });
        self
    }

    pub(crate) fn table_projections(
        mut self,
        projections: BTreeMap<String, ViewerTableProjection>,
    ) -> Self {
        self.table_projections = projections;
        self
    }

    pub(crate) fn table_row_metrics(
        mut self,
        metrics: BTreeMap<String, ViewerTableRowMetrics>,
    ) -> Self {
        self.table_row_metrics = metrics;
        self
    }

    #[cfg(test)]
    pub(crate) fn with_table_projection(
        mut self,
        node_id: &str,
        projection: ViewerTableProjection,
    ) -> Self {
        self.table_projections
            .insert(node_id.to_owned(), projection);
        self
    }

    pub(crate) fn interaction(mut self, value: ViewerInteractionConfig) -> Self {
        self.interaction = value;
        self
    }

    pub(crate) fn with_media_max_width(mut self, value: u32) -> Self {
        self.max_media_width = value;
        self
    }

    pub(crate) fn diagram_viewports(
        mut self,
        value: &'a BTreeMap<String, DiagramViewportState>,
    ) -> Self {
        self.diagram_viewports = Some(value);
        self
    }

    pub(crate) fn image_viewports(
        mut self,
        value: &'a BTreeMap<String, DiagramViewportState>,
    ) -> Self {
        self.image_viewports = Some(value);
        self
    }

    pub(crate) fn task_state_overrides(
        mut self,
        value: &'a BTreeMap<String, ViewerTaskState>,
    ) -> Self {
        self.task_state_overrides = Some(value);
        self
    }

    pub(crate) fn copied_code_node_ids(mut self, value: &'a BTreeSet<String>) -> Self {
        self.copied_code_node_ids = Some(value);
        self
    }

    pub(crate) fn typography(mut self, value: ViewerTypographyConfig) -> Self {
        self.typography = value;
        self.body_line_height = KucThemeBridge::body_line_height(value);
        self
    }

    pub(crate) fn measured_body_line_height(mut self, value: f32) -> Self {
        self.body_line_height = value;
        self
    }
    pub(crate) fn viewer_node_plan_metrics(mut self, value: Option<ViewerNodePlanMetrics>) -> Self {
        self.viewer_node_plan_metrics = value;
        self
    }

    pub(crate) fn viewer_background(mut self, value: Option<RgbaChannels>) -> Self {
        self.viewer_background = value;
        self
    }

    pub(crate) fn media_control_icons(mut self, value: &KucMediaControlIconSet) -> Self {
        self.media_control_icons = value.clone();
        self
    }

    pub(crate) fn export_surface(mut self, value: bool) -> Self {
        self.export_surface = value;
        self
    }

    #[cfg(test)]
    pub(crate) fn fullscreen_viewport_height(mut self, value: u32) -> Self {
        self.fullscreen_viewport_height = Some(value.max(1));
        self
    }

    pub(crate) fn fullscreen_viewport_size(mut self, width: u32, height: u32) -> Self {
        self.fullscreen_viewport_width = Some(width.max(1));
        self.fullscreen_viewport_height = Some(height.max(1));
        self
    }
}
