use super::{
    DefaultHasher, DiagramViewportStateKey, Hash, Hasher, LazySceneCacheKey, MarkdownSource,
    PreviewBuildAssetMode, PreviewBuildRequest, SourceCacheKey,
};

impl SourceCacheKey {
    pub(super) fn new(source: &MarkdownSource) -> Self {
        Self {
            document_id: source.document_id.clone(),
            content_len: source.content.len(),
            content_hash: Self::content_hash(&source.content),
        }
    }

    pub(super) fn content_hash(content: &str) -> u64 {
        let mut hasher = DefaultHasher::new();
        content.hash(&mut hasher);
        hasher.finish()
    }
}
impl LazySceneCacheKey {
    pub(super) fn new(source: &MarkdownSource, request: &PreviewBuildRequest<'_>) -> Option<Self> {
        if request.asset_mode != PreviewBuildAssetMode::Lazy || request.attach_surface {
            return None;
        }
        Some(Self {
            source: SourceCacheKey::new(source),
            viewport_width_bits: request.viewport.width.to_bits(),
            viewport_height_bits: request.viewport.height.to_bits(),
            dark: request.dark,
            theme: request.theme.clone(),
            mode: request.mode.clone(),
            preview_font_size: request.typography.preview_font_size,
            search_query: request.search.query.clone(),
            search_current_index: request.search.current_index,
            hover_highlight_enabled: request.interaction.hover_highlight_enabled,
            selection_enabled: request.interaction.selection_enabled,
            image_controls_enabled: request.interaction.image_controls_enabled,
            diagram_controls_enabled: request.interaction.diagram_controls_enabled,
            code_controls_enabled: request.interaction.code_controls_enabled,
            diagram_viewports: request
                .diagram_viewports
                .iter()
                .map(|(key, value)| (key.clone(), DiagramViewportStateKey::from(*value)))
                .collect(),
            image_viewports: request
                .image_viewports
                .iter()
                .map(|(key, value)| (key.clone(), DiagramViewportStateKey::from(*value)))
                .collect(),
            task_state_overrides: request.task_state_overrides.clone(),
            accordion_open_overrides: request.accordion_open_overrides.clone(),
            copied_code_node_ids: request.copied_code_node_ids.clone(),
        })
    }
}
