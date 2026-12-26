use super::CAPTURE_TARGET_TOP_MARGIN;
use super::{
    StorybookError, StorybookHostActionHits, StorybookMouseButton, StorybookPointer,
    StorybookPreviewArea, StorybookWindow, UiTextSpanAction,
};

impl StorybookWindow {
    pub(super) fn document_hover_point_for_window_smoke(
        &mut self,
        width: usize,
        height: usize,
    ) -> Result<(String, StorybookPointer), StorybookError> {
        let scene = self
            .scene
            .as_ref()
            .ok_or("window hover screenshot smoke scene missing")?;
        let target = scene
            .targets
            .iter()
            .find(|target| target.rect.width > 0.0 && target.rect.height > 0.0)
            .ok_or("window hover screenshot smoke target missing")?;
        let document_x = target.rect.x + target.rect.width / 2.0;
        let document_y = target.rect.y + target.rect.height / 2.0;
        let node_id = target.node_id.0.clone();
        self.scroll_y = (document_y - CAPTURE_TARGET_TOP_MARGIN).max(0.0);
        let area = StorybookPreviewArea::for_window(width, height, self.scroll_y);
        let (x, y) = area.canvas_point_for_document_point(document_x, document_y);
        Ok((
            node_id,
            StorybookPointer::new(x, y, StorybookMouseButton::Left),
        ))
    }

    pub(super) fn footnote_reference_point_for_window_smoke(
        &mut self,
        label: &str,
        target: &str,
        width: usize,
        height: usize,
    ) -> Result<(f32, StorybookPointer), StorybookError> {
        let scene = self
            .scene
            .as_ref()
            .ok_or("window footnote screenshot smoke scene missing")?;
        let action = StorybookHostActionHits::hits(scene, width)
            .into_iter()
            .filter(|hit| Self::is_text_open_link_action(hit, label, target))
            .min_by_key(|hit| hit.rect.area())
            .ok_or("window footnote screenshot smoke reference action hit missing")?;
        let definition_y = scene
            .target_for_internal_anchor(target)
            .ok_or("window footnote screenshot smoke definition target missing")?
            .rect
            .y;
        let (document_x, document_y) = action.center_point();
        self.scroll_y = (document_y - CAPTURE_TARGET_TOP_MARGIN).max(0.0);
        self.frame_cache = None;
        let area = StorybookPreviewArea::for_window(width, height, self.scroll_y);
        let (x, y) = area.canvas_point_for_document_point(document_x, document_y);
        Ok((
            definition_y,
            StorybookPointer::new(x, y, StorybookMouseButton::Left),
        ))
    }

    pub(super) fn scroll_to_table_for_window_smoke(
        &mut self,
        _width: usize,
        height: usize,
    ) -> Result<f32, StorybookError> {
        let scene = self
            .scene
            .as_ref()
            .ok_or("window table screenshot smoke scene missing")?;
        let target = scene
            .targets
            .iter()
            .find(|target| {
                target.source.raw.text.contains("Feature | Status | Notes")
                    || target.source.raw.text.contains("Feature\nStatus\nNotes")
            })
            .ok_or("window table screenshot smoke table target missing")?;
        let max_scroll = (scene.content_height - height as f32).max(0.0);
        self.scroll_y = (target.rect.y - CAPTURE_TARGET_TOP_MARGIN).clamp(0.0, max_scroll);
        self.frame_cache = None;
        Ok(target.rect.y)
    }

    fn is_text_open_link_action(
        hit: &katana_ui_core_storybook::UiTreeHostActionHit,
        label: &str,
        target: &str,
    ) -> bool {
        matches!(
            hit.action.text_span_action(),
            Some(UiTextSpanAction::OpenLink { target: action_target })
                if hit.action.label == label && action_target == target
        )
    }

    pub(super) fn require_document_y_visible_for_window_smoke(
        &self,
        document_y: f32,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        let visible_bottom = self.scroll_y
            + StorybookPreviewArea::for_window(width, height, self.scroll_y).height as f32;
        if self.scroll_y <= document_y && document_y < visible_bottom {
            return Ok(());
        }
        Err(format!(
            "window footnote screenshot smoke target is not visible: scroll={} target={} bottom={visible_bottom}",
            self.scroll_y, document_y
        )
        .into())
    }
}
