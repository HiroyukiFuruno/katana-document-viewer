use super::{FrameRenderRequest, StorybookFrameRenderer};
use crate::canvas::Canvas;
use crate::catalog::StorybookFixture;
use crate::preview::PreviewScene;
use crate::sidebar::StorybookSidebarScroll;
use crate::sidebar_settings_state::StorybookSettingsState;
use katana_document_viewer::{ViewerInteractionConfig, ViewerTypographyConfig};
use katana_ui_core::molecule::FileTreeState;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

const MAX_TEST_SIDEBAR_CACHE_ENTRIES: usize = 8;

#[cfg(test)]
pub(crate) fn cached_test_sidebar(request: &FrameRenderRequest<'_>) -> Canvas {
    let key = FrameSidebarCacheKey::from_request(request);
    let cache = TEST_SIDEBAR_CACHE.get_or_init(|| Mutex::new(Vec::new()));
    let Ok(mut entries) = cache.lock() else {
        return StorybookFrameRenderer::render_sidebar(request);
    };
    if let Some(entry) = entries.iter().find(|entry| entry.key == key) {
        return entry.canvas.clone();
    }
    let canvas = StorybookFrameRenderer::render_sidebar(request);
    entries.retain(|entry| entry.key != key);
    entries.push(FrameSidebarCacheEntry {
        key,
        canvas: canvas.clone(),
    });
    while entries.len() > MAX_TEST_SIDEBAR_CACHE_ENTRIES {
        entries.remove(0);
    }
    canvas
}

#[cfg(test)]
static TEST_SIDEBAR_CACHE: OnceLock<Mutex<Vec<FrameSidebarCacheEntry>>> = OnceLock::new();

#[cfg(test)]
struct FrameSidebarCacheEntry {
    key: FrameSidebarCacheKey,
    canvas: Canvas,
}

#[cfg(test)]
#[derive(Clone, PartialEq, Eq)]
struct FrameSidebarCacheKey {
    width: usize,
    height: usize,
    fixtures: Vec<FrameSidebarFixtureKey>,
    selected_index: usize,
    sidebar_scroll: StorybookSidebarScroll,
    file_tree_state: FileTreeState,
    settings_state: StorybookSettingsState,
    dark: bool,
    interaction: ViewerInteractionConfig,
    typography: ViewerTypographyConfig,
    scene: Option<FrameSidebarSceneKey>,
}

#[cfg(test)]
impl FrameSidebarCacheKey {
    fn from_request(request: &FrameRenderRequest<'_>) -> Self {
        Self {
            width: request.width,
            height: request.height,
            fixtures: request
                .fixtures
                .iter()
                .map(FrameSidebarFixtureKey::from)
                .collect(),
            selected_index: request.selected_index,
            sidebar_scroll: request.sidebar_scroll,
            file_tree_state: request.file_tree_state.clone(),
            settings_state: request.settings_state.clone(),
            dark: request.dark,
            interaction: request.interaction.clone(),
            typography: request.typography,
            scene: request.scene.map(FrameSidebarSceneKey::from),
        }
    }
}

#[cfg(test)]
#[derive(Clone, PartialEq, Eq)]
struct FrameSidebarFixtureKey {
    label: String,
    path: PathBuf,
}

#[cfg(test)]
impl From<&StorybookFixture> for FrameSidebarFixtureKey {
    fn from(fixture: &StorybookFixture) -> Self {
        Self {
            label: fixture.label.clone(),
            path: fixture.path.clone(),
        }
    }
}

#[cfg(test)]
#[derive(Clone, PartialEq, Eq)]
struct FrameSidebarSceneKey {
    mode: katana_document_viewer::ViewerMode,
    slide_current: usize,
    slide_max: usize,
    node_count: usize,
    loaded_assets: usize,
    failed_assets: usize,
    image_surfaces: usize,
    surface: Option<FrameSidebarSurfaceKey>,
    typography: ViewerTypographyConfig,
}

#[cfg(test)]
impl From<&PreviewScene> for FrameSidebarSceneKey {
    fn from(scene: &PreviewScene) -> Self {
        Self {
            mode: scene.mode.clone(),
            slide_current: scene.slideshow_current_page,
            slide_max: scene.slideshow_max_page,
            node_count: scene.node_count,
            loaded_assets: scene.loaded_asset_count,
            failed_assets: scene.failed_asset_count,
            image_surfaces: scene.image_surface_count,
            surface: scene.surface.as_ref().map(FrameSidebarSurfaceKey::from),
            typography: scene.typography,
        }
    }
}

#[cfg(test)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct FrameSidebarSurfaceKey {
    width: u32,
    height: u32,
}

#[cfg(test)]
impl From<&katana_document_viewer::PreviewSurfaceImage> for FrameSidebarSurfaceKey {
    fn from(surface: &katana_document_viewer::PreviewSurfaceImage) -> Self {
        Self {
            width: surface.width,
            height: surface.height,
        }
    }
}

#[cfg(test)]
#[path = "frame_cache_tests.rs"]
mod tests;
