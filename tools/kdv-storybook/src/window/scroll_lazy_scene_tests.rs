use super::StorybookWindow;
use crate::args::StorybookArgs;
use crate::catalog::{FixtureCatalog, StorybookFixture};
use crate::layout::{
    StorybookPreviewArea, preview_viewport_height as window_preview_viewport_height,
};
use crate::mouse::mouse_test_support::{WINDOW_HEIGHT, WINDOW_WIDTH, pointer_for_media_action};
use crate::preview::PreviewBuilder;
use katana_document_viewer::{DiagramRenderEngine, DiagramRenderRequest, RenderedDiagram};
use std::path::PathBuf;
use std::sync::Arc;

const FRAME_WIDTH: usize = 1280;
const FRAME_HEIGHT: usize = 720;
const PREVIEW_HEIGHT: f32 = 600.0;

fn sample_window() -> StorybookWindow {
    StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::default(),
    )
}

fn sample_window_with_fast_diagram_engine() -> StorybookWindow {
    StorybookWindow::new(
        StorybookArgs::default(),
        catalog_with("katana/sample.md"),
        PreviewBuilder::with_diagram_engine(Arc::new(FastDiagramEngine)),
    )
}

fn sequence_diagram_start_scroll(
    storybook: &StorybookWindow,
    height: usize,
) -> Result<f32, Box<dyn std::error::Error>> {
    let heading_y = sequence_diagram_heading_y(storybook)?;
    let scene = storybook.scene_for_tests().ok_or("scene missing")?;
    let max_scroll =
        (scene.content_height - window_preview_viewport_height(height) as f32).max(0.0);
    Ok((heading_y - 120.0).clamp(0.0, max_scroll))
}

fn sequence_diagram_heading_y(
    storybook: &StorybookWindow,
) -> Result<f32, Box<dyn std::error::Error>> {
    Ok(
        sequence_diagram_heading_target(storybook.scene_for_tests().ok_or("scene missing")?)?
            .rect
            .y,
    )
}

fn sequence_diagram_heading_target(
    scene: &crate::preview::PreviewScene,
) -> Result<&katana_document_viewer::ViewerTarget, Box<dyn std::error::Error>> {
    scene
        .targets
        .iter()
        .find(|target| target.source.raw.text.contains("10.2 Sequence Diagram"))
        .ok_or_else(|| "Sequence Diagram heading target missing".into())
}

fn table_start_scroll(
    storybook: &StorybookWindow,
    height: usize,
) -> Result<f32, Box<dyn std::error::Error>> {
    let table_y = table_target_y(storybook)?;
    let scene = storybook.scene_for_tests().ok_or("scene missing")?;
    let max_scroll =
        (scene.content_height - window_preview_viewport_height(height) as f32).max(0.0);
    Ok((table_y - 120.0).clamp(0.0, max_scroll))
}

fn table_target_y(storybook: &StorybookWindow) -> Result<f32, Box<dyn std::error::Error>> {
    Ok(
        table_target(storybook.scene_for_tests().ok_or("scene missing")?)?
            .rect
            .y,
    )
}

fn table_target(
    scene: &crate::preview::PreviewScene,
) -> Result<&katana_document_viewer::ViewerTarget, Box<dyn std::error::Error>> {
    scene
        .targets
        .iter()
        .find(|target| {
            target.source.raw.text.contains("Feature | Status | Notes")
                || target.source.raw.text.contains("Feature\nStatus\nNotes")
        })
        .ok_or_else(|| "table target missing".into())
}

fn table_hover_point(table_y: f32, scroll_y: f32) -> (f32, f32) {
    let area = StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, scroll_y);
    area.canvas_point_for_document_point(120.0, table_y + 32.0)
}

fn catalog_with(path: &str) -> FixtureCatalog {
    FixtureCatalog {
        fixtures: vec![StorybookFixture {
            label: path.to_string(),
            path: fixture_path(path),
        }],
    }
}

fn fixture_path(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets/fixtures/{path}"))
}

struct FastDiagramEngine;

impl DiagramRenderEngine for FastDiagramEngine {
    fn render(&self, request: DiagramRenderRequest<'_>) -> Result<RenderedDiagram, String> {
        Ok(RenderedDiagram {
            node_id: request.node_id.to_string(),
            kind: "mermaid".to_string(),
            svg: format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"240\" height=\"120\" \
                 viewBox=\"0 0 240 120\"><text x=\"16\" y=\"64\">{}</text></svg>",
                request.node_id
            ),
        })
    }
}

fn preview_viewport_height() -> f32 {
    (WINDOW_HEIGHT - crate::layout::HEADER_HEIGHT) as f32
}

#[path = "scroll_lazy_scene_tests/diagram_zoom.rs"]
mod diagram_zoom;
#[path = "scroll_lazy_scene_tests/diff_stats.rs"]
mod diff_stats;
#[path = "scroll_lazy_scene_tests/retina_redraw.rs"]
mod retina_redraw;
#[path = "scroll_lazy_scene_tests/scroll_band.rs"]
mod scroll_band;
#[path = "scroll_lazy_scene_tests/table_hover.rs"]
mod table_hover;
use diff_stats::{DiffStats, preview_diff_stats, source_diff_stats};
