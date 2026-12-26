use super::{
    StorybookError, StorybookHostActionHits, StorybookMouseButton, StorybookPointer,
    StorybookPreviewArea, StorybookWindow, ViewerMode, ViewerSlideshowControlAction,
    require_frame_diff, write_canvas_png, write_stage_canvas_png,
};

impl StorybookWindow {
    pub(crate) fn run_slideshow_screenshot_smoke(mut self) -> Result<(), StorybookError> {
        let width = self.args.width;
        let height = self.args.height;
        let output = self.args.screenshot_output.clone();
        self.update_frame_size(width, height);
        self.update_scene(width, height)?;
        let document = self.render_canvas(width, height);

        if !self.apply_settings_field(
            crate::settings_action::StorybookSettingsField::Mode,
            width,
            height,
        )? {
            return Err("slideshow screenshot smoke mode switch did not update".into());
        }
        self.update_scene(width, height)?;
        let mode = self.render_canvas(width, height);
        require_frame_diff(
            &document,
            &mode,
            "slideshow screenshot smoke mode frame did not change",
        )?;
        write_stage_canvas_png(&output, "mode", &mode)?;

        self.apply_slideshow_control_for_smoke(
            ViewerSlideshowControlAction::NextPage,
            width,
            height,
        )?;
        let next = self.render_canvas(width, height);
        require_frame_diff(
            &mode,
            &next,
            "slideshow screenshot smoke next frame did not change",
        )?;
        write_stage_canvas_png(&output, "next", &next)?;

        self.apply_slideshow_control_for_smoke(
            ViewerSlideshowControlAction::PreviousPage,
            width,
            height,
        )?;
        let previous = self.render_canvas(width, height);
        require_frame_diff(
            &next,
            &previous,
            "slideshow screenshot smoke previous frame did not change",
        )?;
        write_stage_canvas_png(&output, "previous", &previous)?;

        self.apply_slideshow_control_for_smoke(ViewerSlideshowControlAction::Close, width, height)?;
        self.update_scene(width, height)?;
        let closed = self.render_canvas(width, height);
        require_frame_diff(
            &previous,
            &closed,
            "slideshow screenshot smoke close frame did not change",
        )?;
        write_stage_canvas_png(&output, "close", &closed)?;
        write_canvas_png(&output, &closed)?;
        println!(
            "storybook-slideshow-screenshot-smoke: ok path={} stages=mode,next,previous,close",
            output.display()
        );
        Ok(())
    }

    pub(in crate::window) fn apply_slideshow_control_for_smoke(
        &mut self,
        action: ViewerSlideshowControlAction,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        if self.mode != ViewerMode::Slideshow {
            return Err("slideshow screenshot smoke expected slideshow mode".into());
        }
        let pointer = self.slideshow_control_pointer_for_smoke(action, width, height)?;
        if !self.apply_canvas_click(pointer, width, height)? {
            return Err(format!(
                "slideshow screenshot smoke action did not dispatch: {}",
                action.host_action_id()
            )
            .into());
        }
        Ok(())
    }

    fn slideshow_control_pointer_for_smoke(
        &self,
        action: ViewerSlideshowControlAction,
        width: usize,
        height: usize,
    ) -> Result<StorybookPointer, StorybookError> {
        let scene = self
            .scene
            .as_ref()
            .ok_or_else(|| "slideshow screenshot smoke scene missing".to_string())?;
        let action_id = action.host_action_id();
        let hit = StorybookHostActionHits::hits(scene, width)
            .into_iter()
            .find(|hit| hit.action.action_id == action_id)
            .ok_or_else(|| format!("slideshow screenshot smoke action hit missing: {action_id}"))?;
        let (document_x, document_y) = hit.center_point();
        let area = StorybookPreviewArea::for_window(width, height, 0.0);
        let (x, y) = area.canvas_point_for_document_point(document_x, document_y);
        Ok(StorybookPointer::new(x, y, StorybookMouseButton::Left))
    }
}
