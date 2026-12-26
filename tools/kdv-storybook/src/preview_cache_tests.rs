use super::PreviewBuilder;
use crate::catalog::StorybookFixture;
use crate::preview_build_request::{PreviewBuildAssetMode, PreviewBuildRequest};
use katana_document_viewer::{
    DiagramViewportState, ViewerInteractionConfig, ViewerMode, ViewerSearchState,
    ViewerTypographyConfig, ViewerVector, ViewerViewport,
};
use std::collections::BTreeMap;
use std::path::PathBuf;

fn request(
    fixture: &StorybookFixture,
    diagram_viewports: BTreeMap<String, DiagramViewportState>,
) -> PreviewBuildRequest<'_> {
    PreviewBuildRequest {
        fixture,
        viewport: ViewerViewport {
            width: 900.0,
            height: 600.0,
        },
        dark: true,
        theme: None,
        interaction: ViewerInteractionConfig::default(),
        mode: ViewerMode::Document,
        typography: Default::default(),
        search: ViewerSearchState::default(),
        diagram_viewports,
        image_viewports: BTreeMap::new(),
        task_state_overrides: BTreeMap::new(),
        accordion_open_overrides: BTreeMap::new(),
        copied_code_node_ids: Default::default(),
        asset_mode: PreviewBuildAssetMode::VisibleAndNearViewport,
        attach_surface: true,
        export_surface: false,
    }
}

fn lazy_request(fixture: &StorybookFixture) -> PreviewBuildRequest<'_> {
    PreviewBuildRequest {
        fixture,
        viewport: ViewerViewport {
            width: 900.0,
            height: 600.0,
        },
        dark: true,
        theme: None,
        interaction: ViewerInteractionConfig::default(),
        mode: ViewerMode::Document,
        typography: Default::default(),
        search: ViewerSearchState::default(),
        diagram_viewports: BTreeMap::new(),
        image_viewports: BTreeMap::new(),
        task_state_overrides: BTreeMap::new(),
        accordion_open_overrides: BTreeMap::new(),
        copied_code_node_ids: Default::default(),
        asset_mode: PreviewBuildAssetMode::Lazy,
        attach_surface: false,
        export_surface: false,
    }
}

fn fixture(path: &str) -> StorybookFixture {
    StorybookFixture {
        label: path.to_string(),
        path: fixture_path(path),
    }
}

fn fixture_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets/fixtures/{path}"))
}

#[path = "preview_cache_tests/scene_keys_tests.rs"]
mod scene_keys;

#[path = "preview_cache_tests/assets_tests.rs"]
mod assets;
