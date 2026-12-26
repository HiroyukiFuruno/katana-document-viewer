use super::{
    Canvas, KUC_DARK_ACCENT, SIDEBAR_CONTENT_INSET, SettingsListAction, SettingsValue,
    SidebarHitResult, StorybookError, StorybookMouseButton, StorybookPointer,
    StorybookSettingsField, StorybookSidebar, StorybookSidebarRequest, StorybookWindow,
    SurfaceArea, interactive_window_size, render_ui_tree_for_theme_flag, sidebar_content_height,
    sidebar_content_width, sidebar_content_x,
};

impl StorybookWindow {
    pub fn print_live_dark_toggle_point(mut self) -> Result<(), StorybookError> {
        let (width, height) = interactive_window_size(self.args.width, self.args.height);
        self.update_frame_size(width, height);
        self.update_scene_for_refresh(width, height)?;
        let (x, y) = self.live_dark_toggle_point_for_acceptance(width, height)?;
        println!("{x:.1} {y:.1}");
        Ok(())
    }

    pub fn run_live_acceptance_artifact(mut self) -> Result<(), StorybookError> {
        const ACCEPTANCE_SCALE: f32 = 2.0;

        let width = self.args.width;
        let height = self.args.height;
        let dark_output = self.args.screenshot_output.clone();
        let light_output = self.args.light_screenshot_output.clone();

        self.dark = true;
        self.update_frame_size(width, height);
        self.update_scene_loaded(width, height)?;
        let dark = self.render_canvas_scaled(width, height, ACCEPTANCE_SCALE);
        crate::window::window_clipboard_smoke::write_canvas_png(&dark_output, &dark)?;

        let (x, y) = self.live_dark_toggle_point_for_acceptance(width, height)?;
        let pointer = StorybookPointer::new(x, y, StorybookMouseButton::Left);
        if !self.apply_canvas_click(pointer, width, height)? {
            return Err("live acceptance headless click did not dispatch".into());
        }
        if self.dark {
            return Err("live acceptance headless click did not switch dark off".into());
        }

        self.update_scene_loaded(width, height)?;
        let light = self.render_canvas_scaled(width, height, ACCEPTANCE_SCALE);
        crate::window::window_clipboard_smoke::write_canvas_png(&light_output, &light)?;

        println!(
            "storybook live acceptance headless artifact ready width={width} height={height} scale={ACCEPTANCE_SCALE:.1} dark={} light={}",
            dark_output.display(),
            light_output.display()
        );
        println!(
            "storybook live acceptance clicked dark toggle at x={x:.1} y={y:.1} source=headless-kuc-action"
        );
        Ok(())
    }

    pub(crate) fn live_dark_toggle_point_for_acceptance(
        &self,
        width: usize,
        height: usize,
    ) -> Result<(f32, f32), StorybookError> {
        let canvas = self.render_sidebar_canvas_for_live_acceptance(width, height);
        let (x, y) = dark_toggle_track_center_from_sidebar_canvas(&canvas)?;
        let interaction = self.compute_sidebar_interaction_for_canvas_point(x, y, width, height);
        match interaction.action {
            Some(SidebarHitResult::SettingsAction(SettingsListAction::UpdateField {
                field_id,
                value: SettingsValue::Bool(false),
            })) if field_id == StorybookSettingsField::Dark.id() => Ok((x, y)),
            other => Err(format!(
                "live dark toggle point did not resolve to dark=false settings action: point=({x},{y}) action={other:?}"
            )
            .into()),
        }
    }

    fn render_sidebar_canvas_for_live_acceptance(&self, width: usize, height: usize) -> Canvas {
        let content_width = sidebar_content_width();
        let content_height = sidebar_content_height(height);
        let tree = StorybookSidebar::render(StorybookSidebarRequest {
            fixtures: &self.catalog.fixtures,
            selected_index: self.selected_index,
            scene: self.scene.as_ref(),
            dark: self.dark,
            interaction: &self.interaction,
            typography: self.typography,
            file_tree_state: self.file_tree_state.clone(),
            settings_state: &self.settings_state,
            width: content_width,
            height: content_height,
            preview_width: width,
            preview_height: height,
            scroll: self.sidebar_scroll,
        });
        let mut canvas = Canvas::new(content_width, content_height, 0);
        render_ui_tree_for_theme_flag(
            &mut canvas,
            tree.root(),
            SurfaceArea {
                x: 0,
                y: 0,
                width: content_width,
                height: content_height,
                scroll_y: 0.0,
            },
            self.dark,
        );
        canvas
    }
}
fn dark_toggle_track_center_from_sidebar_canvas(
    canvas: &Canvas,
) -> Result<(f32, f32), StorybookError> {
    let min_y = canvas.height() / 3;
    let mut found = false;
    let mut min_x = usize::MAX;
    let mut min_track_y = usize::MAX;
    let mut max_x = 0usize;
    let mut max_track_y = 0usize;
    for y in min_y..canvas.height() {
        let mut row_has_accent = false;
        for x in 0..canvas.width() {
            if canvas.pixels()[y * canvas.width() + x] == KUC_DARK_ACCENT {
                found = true;
                row_has_accent = true;
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_track_y = min_track_y.min(y);
                max_track_y = max_track_y.max(y);
            }
        }
        if found && !row_has_accent && y.saturating_sub(max_track_y) > 2 {
            break;
        }
    }
    if !found {
        return Err("live dark toggle track was not found in rendered KUC sidebar".into());
    }
    let scale = canvas.scale_factor();
    let local_x = ((min_x + max_x) as f32 + 1.0) / (2.0 * scale);
    let local_y = ((min_track_y + max_track_y) as f32 + 1.0) / (2.0 * scale);
    Ok((
        sidebar_content_x() as f32 + local_x,
        SIDEBAR_CONTENT_INSET as f32 + local_y,
    ))
}
