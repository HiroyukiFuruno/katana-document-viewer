use crate::preview_build_request::{PreviewBuildAssetMode, PreviewBuildRequest};
use crate::preview_scene::PreviewScene;
use katana_document_viewer::{
    Artifact, DiagramViewportState, KdvThemeSnapshot, MarkdownSource, PreviewConfig, PreviewError,
    PreviewOutput, PreviewOutputFactory, PreviewRenderEngine, ViewerMode, ViewerStateEngine,
    ViewerTaskState,
};
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

const DEFAULT_LINE_HEIGHT: f32 = 20.0;
const MAX_CACHED_OUTPUTS: usize = 16;

#[derive(Default)]
pub(crate) struct PreviewBuilderCache {
    parsed_outputs: Vec<CachedParsedOutput>,
    artifact_outputs: Vec<CachedArtifactOutput>,
    lazy_scenes: Vec<CachedLazyScene>,
    parsed_hits: usize,
    parsed_misses: usize,
    artifact_hits: usize,
    artifact_misses: usize,
    lazy_scene_hits: usize,
    lazy_scene_misses: usize,
}

impl PreviewBuilderCache {
    #[cfg(test)]
    pub(crate) fn stats(&self) -> PreviewBuilderCacheStats {
        PreviewBuilderCacheStats {
            parsed_hits: self.parsed_hits,
            parsed_misses: self.parsed_misses,
            artifact_hits: self.artifact_hits,
            artifact_misses: self.artifact_misses,
            cached_artifact_count: self.cached_artifact_count(),
            lazy_scene_hits: self.lazy_scene_hits,
            lazy_scene_misses: self.lazy_scene_misses,
        }
    }
}

struct CachedParsedOutput {
    source: SourceCacheKey,
    output: PreviewOutput,
}

impl CachedParsedOutput {
    fn new(source: &MarkdownSource, output: &PreviewOutput) -> Self {
        let mut output = output.clone();
        output.surface = None;
        Self {
            source: SourceCacheKey::new(source),
            output,
        }
    }

    fn matches(&self, source: &MarkdownSource) -> bool {
        self.source == SourceCacheKey::new(source)
    }
}

struct CachedArtifactOutput {
    source: SourceCacheKey,
    dark: bool,
    theme_fingerprint: String,
    output: PreviewOutput,
}

impl CachedArtifactOutput {
    fn new(
        source: &MarkdownSource,
        config: &PreviewConfig,
        dark: bool,
        output: &PreviewOutput,
    ) -> Self {
        let mut output = output.clone();
        output.surface = None;
        Self {
            source: SourceCacheKey::new(source),
            dark,
            theme_fingerprint: config.theme.fingerprint.clone(),
            output,
        }
    }

    fn matches(&self, source: &MarkdownSource, dark: bool, theme_fingerprint: &str) -> bool {
        self.dark == dark
            && self.theme_fingerprint == theme_fingerprint
            && self.source == SourceCacheKey::new(source)
    }
}

struct CachedLazyScene {
    key: LazySceneCacheKey,
    scene: PreviewScene,
}

#[derive(Clone, PartialEq, Eq)]
struct SourceCacheKey {
    document_id: Option<String>,
    content_len: usize,
    content_hash: u64,
}

#[derive(Clone, PartialEq, Eq)]
struct LazySceneCacheKey {
    source: SourceCacheKey,
    viewport_width_bits: u32,
    viewport_height_bits: u32,
    dark: bool,
    theme: Option<KdvThemeSnapshot>,
    mode: ViewerMode,
    preview_font_size: u16,
    search_query: String,
    search_current_index: Option<usize>,
    hover_highlight_enabled: bool,
    selection_enabled: bool,
    image_controls_enabled: bool,
    diagram_controls_enabled: bool,
    code_controls_enabled: bool,
    diagram_viewports: Vec<(String, DiagramViewportStateKey)>,
    image_viewports: Vec<(String, DiagramViewportStateKey)>,
    task_state_overrides: BTreeMap<String, ViewerTaskState>,
    accordion_open_overrides: BTreeMap<String, bool>,
    copied_code_node_ids: BTreeSet<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct DiagramViewportStateKey {
    zoom_bits: u32,
    pan_x_bits: u32,
    pan_y_bits: u32,
    fullscreen_open: bool,
    help_requested: bool,
}

impl From<DiagramViewportState> for DiagramViewportStateKey {
    fn from(value: DiagramViewportState) -> Self {
        Self {
            zoom_bits: value.zoom.to_bits(),
            pan_x_bits: value.pan.x.to_bits(),
            pan_y_bits: value.pan.y.to_bits(),
            fullscreen_open: value.fullscreen_open,
            help_requested: value.help_requested,
        }
    }
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PreviewBuilderCacheStats {
    pub(crate) parsed_hits: usize,
    pub(crate) parsed_misses: usize,
    pub(crate) artifact_hits: usize,
    pub(crate) artifact_misses: usize,
    pub(crate) cached_artifact_count: usize,
    pub(crate) lazy_scene_hits: usize,
    pub(crate) lazy_scene_misses: usize,
}

#[path = "preview_cache/storage.rs"]
mod storage;

#[path = "preview_cache/artifacts.rs"]
mod artifacts;

#[path = "preview_cache/keys.rs"]
mod keys;
