use super::{
    DIAGRAM_FIXTURE_LABEL, DIAGRAM_SMOKE_ACTIONS, DIAGRAM_SMOKE_DOCUMENT_HEIGHT,
    DiagramSmokeAction, PreviewBuildAssetMode, PreviewBuildRequest, StorybookError,
    StorybookPreviewArea, StorybookWindow, ViewerViewport, render_size_for_minifb_window,
};

impl StorybookWindow {
    pub(crate) fn run_window_diagram_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        let fixture_label = self.diagram_smoke_fixture_label();
        self.select_fixture_for_window_smoke(&fixture_label)?;
        let mut window = self.create_window()?;
        let (width, height) = render_size_for_minifb_window(&window);
        self.update_frame_size(width, height);
        self.update_full_height_diagram_scene_for_window_smoke(width, height)?;
        self.update_window_buffer(&mut window, width, height, true)?;
        let base = self.presented_frame_for_current_window(width, height)?;
        let mut last = base.clone();
        let mut stages = Vec::new();

        for action in DIAGRAM_SMOKE_ACTIONS {
            let next = self.apply_diagram_action_for_window_smoke(
                &mut window,
                action,
                width,
                height,
                &last,
            )?;
            if action.requires_frame_diff {
                last = next;
                stages.push(action.stage);
            }
        }

        crate::window::window_clipboard_smoke::write_canvas_png_with_current_alias(
            &self.args.screenshot_output,
            &base,
        )?;
        println!(
            "storybook-window-diagram-screenshot-smoke: ok path={} fixture={} actions={} stages={}",
            self.args.screenshot_output.display(),
            fixture_label,
            DIAGRAM_SMOKE_ACTIONS
                .iter()
                .map(|action| action.command)
                .collect::<Vec<_>>()
                .join(","),
            stages.join(",")
        );
        Ok(())
    }

    pub(super) fn diagram_smoke_requires_frame_diff(&self, action: &DiagramSmokeAction) -> bool {
        action.requires_frame_diff && !self.args.diagram_smoke_fixture.ends_with(".drawio")
    }

    fn diagram_smoke_fixture_label(&self) -> String {
        if self.args.diagram_smoke_fixture.trim().is_empty() {
            return DIAGRAM_FIXTURE_LABEL.to_string();
        }
        self.args.diagram_smoke_fixture.clone()
    }

    pub(super) fn update_full_height_diagram_scene_for_window_smoke(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        let fixture = self.catalog.fixtures[self.selected_index].clone();
        let area = StorybookPreviewArea::for_window(width, height, 0.0);
        let viewport = if self.fullscreen_diagram_active() {
            ViewerViewport {
                width: width as f32,
                height: height as f32,
            }
        } else {
            ViewerViewport {
                width: area.width as f32,
                height: DIAGRAM_SMOKE_DOCUMENT_HEIGHT,
            }
        };
        let scene = self.preview.build_scene(PreviewBuildRequest {
            fixture: &fixture,
            viewport,
            dark: self.dark,
            theme: None,
            interaction: self.interaction.clone(),
            mode: self.mode.clone(),
            typography: self.typography,
            search: self.search.clone(),
            diagram_viewports: self.diagram_viewports.clone(),
            image_viewports: self.image_viewports.clone(),
            task_state_overrides: self.task_state_overrides.clone(),
            accordion_open_overrides: self.accordion_open_overrides.clone(),
            copied_code_node_ids: self.copied_code_node_ids.clone(),
            asset_mode: PreviewBuildAssetMode::VisibleAndNearViewport,
            attach_surface: false,
            export_surface: false,
        })?;
        self.scene = Some(scene);
        self.asset_job = None;
        self.deferred_asset_job = false;
        self.frame_cache = None;
        Ok(())
    }
}
