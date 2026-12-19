use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::{
    ArtifactId, DiagramViewportState, PreviewSurfaceImage, ViewerMode, ViewerRect, ViewerTarget,
    ViewerTypographyConfig,
};
use katana_document_viewer::{ViewerNodeKind, ViewerNodePlan, ViewerSearchTarget};
use katana_ui_core::raster_host::UiTreeDocumentTypography;
use katana_ui_core::render_model::UiTree;
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::{
    UiTreeHitRect, UiTreeHostActionHit, UiTreeNodeHit, UiTreeRenderArea,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct PreviewScene {
    pub document_id: String,
    pub tree: UiTree,
    pub theme: ThemeSnapshot,
    pub host_action_cache: PreviewSceneHostActionCache,
    pub node_count: usize,
    pub mode: ViewerMode,
    pub typography: ViewerTypographyConfig,
    pub document_typography: UiTreeDocumentTypography,
    pub export_surface: bool,
    pub asset_request_count: usize,
    pub asset_request_key: String,
    pub loaded_asset_count: usize,
    pub failed_asset_count: usize,
    pub image_surface_count: usize,
    pub surface: Option<PreviewSurfaceImage>,
    pub content_height: f32,
    pub scroll_redraw_sensitive_rects: Vec<ViewerRect>,
    pub scroll_redraw_diagram_boundary_rects: Vec<ViewerRect>,
    pub slideshow_current_page: usize,
    pub slideshow_max_page: usize,
    pub diagram_viewports: BTreeMap<String, DiagramViewportState>,
    pub diagram_node_ids: BTreeSet<String>,
    pub search_targets: Vec<ViewerSearchTarget>,
    pub targets: Vec<ViewerTarget>,
    pub target_lookup: BTreeMap<String, usize>,
    pub internal_anchor_lookup: BTreeMap<String, usize>,
    pub warnings: Vec<String>,
}

impl PreviewScene {
    pub(crate) fn fullscreen_diagram_active(&self) -> bool {
        self.diagram_viewports
            .values()
            .any(|state| state.fullscreen_open)
    }

    pub(crate) fn needs_full_preview_redraw_for_scroll(
        &self,
        previous_scroll_y: f32,
        current_scroll_y: f32,
        viewport_height: usize,
    ) -> bool {
        if self.scroll_redraw_sensitive_rects.is_empty() {
            return false;
        }
        let top = previous_scroll_y.min(current_scroll_y).max(0.0);
        let bottom = previous_scroll_y.max(current_scroll_y).max(0.0) + viewport_height as f32;
        self.scroll_redraw_sensitive_rects
            .iter()
            .any(|rect| rect.y < bottom && rect.y + rect.height > top)
    }

    pub(crate) fn scroll_redraw_band_y_for_downward_scroll(
        &self,
        current_scroll_y: f32,
        viewport_height: usize,
        default_band_y: usize,
    ) -> usize {
        scroll_redraw_band_y_for_diagram_boundaries(
            &self.scroll_redraw_diagram_boundary_rects,
            current_scroll_y,
            viewport_height,
            default_band_y,
        )
    }
}

#[derive(Debug, Clone, Default)]
pub struct PreviewSceneHostActionCache {
    entries: Arc<Mutex<Vec<PreviewSceneHostActionHits>>>,
    node_entries: Arc<Mutex<Vec<PreviewSceneNodeHits>>>,
}

impl PreviewSceneHostActionCache {
    pub fn hits_or_insert(
        &self,
        width: usize,
        create: impl FnOnce() -> Vec<UiTreeHostActionHit>,
    ) -> Arc<Vec<UiTreeHostActionHit>> {
        let mut entries = match self.entries.lock() {
            Ok(entries) => entries,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(entry) = entries.iter().find(|entry| entry.width == width) {
            return Arc::clone(&entry.hits);
        }
        let hits = Arc::new(create());
        entries.push(PreviewSceneHostActionHits {
            width,
            hits: Arc::clone(&hits),
        });
        hits
    }

    pub fn node_hits_or_insert(
        &self,
        width: usize,
        create: impl FnOnce() -> Vec<UiTreeNodeHit>,
    ) -> Arc<Vec<UiTreeNodeHit>> {
        let mut entries = match self.node_entries.lock() {
            Ok(entries) => entries,
            Err(poisoned) => poisoned.into_inner(),
        };
        if let Some(entry) = entries.iter().find(|entry| entry.width == width) {
            return Arc::clone(&entry.hits);
        }
        let hits = Arc::new(create());
        entries.push(PreviewSceneNodeHits {
            width,
            hits: Arc::clone(&hits),
        });
        hits
    }
}

#[derive(Debug, Clone)]
struct PreviewSceneHostActionHits {
    width: usize,
    hits: Arc<Vec<UiTreeHostActionHit>>,
}

#[derive(Debug, Clone)]
struct PreviewSceneNodeHits {
    width: usize,
    hits: Arc<Vec<UiTreeNodeHit>>,
}

impl PreviewScene {
    pub fn target_for_node_id(&self, node_id: &str) -> Option<&ViewerTarget> {
        self.target_lookup
            .get(node_id)
            .and_then(|index| self.targets.get(*index))
    }

    pub fn target_for_internal_anchor(&self, anchor: &str) -> Option<&ViewerTarget> {
        let key = anchor.strip_prefix('#').unwrap_or(anchor);
        self.internal_anchor_lookup
            .get(key)
            .and_then(|index| self.targets.get(*index))
    }
}

#[path = "preview_scene_targets.rs"]
mod targets;
use targets::scroll_redraw_band_y_for_diagram_boundaries;
pub(crate) use targets::scroll_redraw_diagram_boundary_rects;
#[cfg(test)]
use targets::sensitive_scroll_redraw_kind;
pub use targets::{scroll_redraw_sensitive_rects, viewer_targets};
#[path = "preview_scene_lookup.rs"]
mod lookup;
pub use lookup::{viewer_internal_anchor_lookup, viewer_target_lookup};

#[cfg(test)]
#[path = "preview_scene_tests.rs"]
mod tests;
