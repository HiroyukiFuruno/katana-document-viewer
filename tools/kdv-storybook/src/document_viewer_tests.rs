use super::{DocumentViewerStorybookHost, KucViewerConfig, KucViewerError, KucViewerPlan};
use katana_document_viewer::{
    MarkdownSource, PreviewConfig, PreviewOutput, PreviewOutputFactory, PreviewSurfaceImage,
    ViewerInteractionConfig, ViewerMode, ViewerSlideshowControlAction, ViewerViewport,
};
use katana_ui_core::render_model::{UI_TASK_TOGGLE_ACTION_ID, UiCursor, UiNode, UiNodeId, UiTone};
use katana_ui_core::theme::ThemeSnapshot;
use katana_ui_core_storybook::{
    Canvas, UiTreeHostActionHit, UiTreeRenderArea, UiTreeStorybookHost,
};

const CONTENT_HEIGHT: f32 = 480.0;
const LONG_DOCUMENT_PARAGRAPH_COUNT: usize = 30;
const VIEWPORT_WIDTH: f32 = 320.0;
const VIEWPORT_HEIGHT: f32 = 240.0;
const RENDER_AREA_WIDTH: usize = 320;
const RENDER_AREA_HEIGHT: usize = 240;
const RUNTIME_SURFACE_WIDTH: u32 = 320;
const RUNTIME_SURFACE_HEIGHT: u32 = 320;
const RUNTIME_SURFACE_CONTENT_HEIGHT: u32 = 320;

trait DocumentViewerStorybookHostTestExt {
    fn render(
        &self,
        canvas: &mut Canvas,
        output: &PreviewOutput,
        config: &KucViewerConfig,
        area: UiTreeRenderArea,
    ) -> Result<KucViewerPlan, KucViewerError>;

    fn host_action_hits(
        &self,
        output: &PreviewOutput,
        config: &KucViewerConfig,
        area: UiTreeRenderArea,
    ) -> Result<Vec<UiTreeHostActionHit>, KucViewerError>;

    fn cursor_at(
        &self,
        output: &PreviewOutput,
        config: &KucViewerConfig,
        area: UiTreeRenderArea,
        x: f32,
        y: f32,
    ) -> Result<UiCursor, KucViewerError>;

    fn hovered_action_node_id_at(
        &self,
        output: &PreviewOutput,
        config: &KucViewerConfig,
        area: UiTreeRenderArea,
        x: f32,
        y: f32,
    ) -> Result<Option<UiNodeId>, KucViewerError>;
}

impl DocumentViewerStorybookHostTestExt for DocumentViewerStorybookHost {
    fn render(
        &self,
        canvas: &mut Canvas,
        output: &PreviewOutput,
        config: &KucViewerConfig,
        area: UiTreeRenderArea,
    ) -> Result<KucViewerPlan, KucViewerError> {
        let plan = self.project(output, config)?;
        ui_tree_host(config).render(canvas, plan.paint_request.tree().root(), area);
        Ok(plan)
    }

    fn host_action_hits(
        &self,
        output: &PreviewOutput,
        config: &KucViewerConfig,
        area: UiTreeRenderArea,
    ) -> Result<Vec<UiTreeHostActionHit>, KucViewerError> {
        let plan = self.project(output, config)?;
        Ok(ui_tree_host(config).host_action_hits(plan.paint_request.tree().root(), area))
    }

    fn cursor_at(
        &self,
        output: &PreviewOutput,
        config: &KucViewerConfig,
        area: UiTreeRenderArea,
        x: f32,
        y: f32,
    ) -> Result<UiCursor, KucViewerError> {
        let hits = self.host_action_hits(output, config, area)?;
        Ok(UiTreeStorybookHost::cursor_for_host_action_hits_at(
            &hits, x, y,
        ))
    }

    fn hovered_action_node_id_at(
        &self,
        output: &PreviewOutput,
        config: &KucViewerConfig,
        area: UiTreeRenderArea,
        x: f32,
        y: f32,
    ) -> Result<Option<UiNodeId>, KucViewerError> {
        let hits = self.host_action_hits(output, config, area)?;
        Ok(UiTreeStorybookHost::hovered_action_node_id_for_host_action_hits_at(&hits, x, y))
    }
}

fn ui_tree_host(config: &KucViewerConfig) -> UiTreeStorybookHost {
    UiTreeStorybookHost::new(config.theme.clone())
}

#[test]
fn document_viewer_host_projects_preview_output_into_kuc_tree()
-> Result<(), Box<dyn std::error::Error>> {
    let output = preview_output("Body")?;
    let plan = DocumentViewerStorybookHost::default().project(&output, &config())?;

    assert_eq!("light", plan.paint_request.tree().root().props().theme_id);
    Ok(())
}

#[path = "document_viewer_tests/document_actions_tests.rs"]
mod document_actions;

#[path = "document_viewer_tests/preview_fixtures_tests.rs"]
mod preview_fixtures;

use preview_fixtures::{
    assert_alert_contract, config, long_document, preview_output,
    preview_output_with_content_height, preview_output_with_mode, render_area,
};
