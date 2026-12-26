use super::{FrameRenderRequest, StorybookFrameRenderer};
use crate::canvas::Canvas;
use crate::catalog::StorybookFixture;
use crate::frame_pixel_guard::StorybookFramePixelGuard;
use crate::layout::StorybookPreviewArea;
use crate::preview::PreviewBuilder;
use crate::preview_build_request::{PreviewBuildAssetMode, PreviewBuildRequest};
use crate::preview_theme_bridge::KucThemeBridge;
use katana_document_viewer::KdvThemeSnapshot;
use katana_document_viewer::{
    ViewerInteractionConfig, ViewerMode, ViewerSearchState, ViewerViewport,
};
use std::path::PathBuf;

const FRAME_WIDTH: usize = 1280;
const FRAME_HEIGHT: usize = 720;
const COMPACT_FRAME_HEIGHT: usize = 640;
const PREVIEW_WIDTH: f32 = 900.0;
const PREVIEW_BACKGROUND: u32 = 0x151515;

struct ScrollFrameTestSupport;

impl ScrollFrameTestSupport {
    fn render_fixture(path: &str, scroll_y: f32) -> Result<Canvas, Box<dyn std::error::Error>> {
        let prepared = Self::prepare_scene(path, FRAME_HEIGHT)?;
        Ok(Self::render_prepared(prepared, scroll_y))
    }

    fn prepare_scene(
        path: &str,
        frame_height: usize,
    ) -> Result<PreparedFrame, Box<dyn std::error::Error>> {
        let fixture = Self::fixture(path);
        let scene = PreviewBuilder::default().build_scene(PreviewBuildRequest {
            fixture: &fixture,
            viewport: ViewerViewport {
                width: PREVIEW_WIDTH,
                height: preview_height(frame_height),
            },
            dark: true,
            theme: None,
            interaction: ViewerInteractionConfig::default(),
            mode: ViewerMode::Document,
            typography: Default::default(),
            search: ViewerSearchState::default(),
            diagram_viewports: Default::default(),
            image_viewports: Default::default(),
            task_state_overrides: Default::default(),
            accordion_open_overrides: Default::default(),
            copied_code_node_ids: Default::default(),
            asset_mode: PreviewBuildAssetMode::Lazy,
            attach_surface: false,
            export_surface: false,
        })?;
        Ok(PreparedFrame {
            fixture,
            content_height: scene.content_height,
            frame_height,
            scene,
        })
    }

    fn render_prepared(prepared: PreparedFrame, scroll_y: f32) -> Canvas {
        StorybookFrameRenderer::render(FrameRenderRequest {
            width: FRAME_WIDTH,
            height: prepared.frame_height,
            fixtures: &[prepared.fixture],
            selected_index: 0,
            scene: Some(&prepared.scene),
            scroll_y,
            sidebar_scroll: Default::default(),
            file_tree_state: Default::default(),
            settings_state: &Default::default(),
            dark: true,
            interaction: &ViewerInteractionConfig::default(),
            typography: Default::default(),
            last_command_label: "none",
            task_context_menu: None,
            hovered_node_id: None,
            hovered_action_node_id: None,
            animation_phase: 0,
        })
    }

    fn fixture(path: &str) -> StorybookFixture {
        StorybookFixture {
            label: path.to_string(),
            path: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(format!("../../assets/fixtures/{path}")),
        }
    }
}

struct PreparedFrame {
    fixture: StorybookFixture,
    scene: crate::preview::PreviewScene,
    content_height: f32,
    frame_height: usize,
}

impl Clone for PreparedFrame {
    fn clone(&self) -> Self {
        Self {
            fixture: self.fixture.clone(),
            scene: self.scene.clone(),
            content_height: self.content_height,
            frame_height: self.frame_height,
        }
    }
}

#[path = "frame_scroll_tests/scroll_bounds_tests.rs"]
mod scroll_bounds;

#[path = "frame_scroll_tests/pixel_checks_tests.rs"]
mod pixel_checks;

use pixel_checks::{
    assert_shell_unchanged, dark_theme_rgb, preview_diff_pixel_count, preview_height,
    tail_background_ratio,
};
