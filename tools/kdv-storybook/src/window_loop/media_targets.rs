use super::CAPTURE_TARGET_TOP_MARGIN;
use super::{
    StorybookError, StorybookHostActionHits, StorybookHostActionRouter, StorybookMediaHostAction,
    StorybookMouseButton, StorybookPointer, StorybookPreviewArea, StorybookWindow,
    ViewerMediaControlKind,
};

impl StorybookWindow {
    pub(super) fn select_fixture_for_window_smoke(
        &mut self,
        label: &str,
    ) -> Result<(), StorybookError> {
        let index = self
            .catalog
            .fixtures
            .iter()
            .position(|fixture| fixture.label == label)
            .ok_or_else(|| format!("window screenshot smoke fixture missing: {label}"))?;
        self.selected_index = index;
        self.reset_fixture_state();
        Ok(())
    }

    pub(super) fn scroll_to_host_action_for_window_smoke(
        &mut self,
        action_id: &str,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        let scene = self
            .scene
            .as_ref()
            .ok_or_else(|| "window screenshot smoke scene missing".to_string())?;
        let (_, document_y) = Self::diagram_smoke_action_document_point(scene, action_id, width)?;
        let max_scroll = (scene.content_height - height as f32).max(0.0);
        self.scroll_y = (document_y - CAPTURE_TARGET_TOP_MARGIN).clamp(0.0, max_scroll);
        self.frame_cache = None;
        Ok(())
    }

    pub(super) fn scroll_to_media_action_for_window_smoke(
        &mut self,
        kind: ViewerMediaControlKind,
        action_id: &str,
        width: usize,
        height: usize,
    ) -> Result<(), StorybookError> {
        let scene = self
            .scene
            .as_ref()
            .ok_or_else(|| "window screenshot smoke scene missing".to_string())?;
        let (_, document_y) =
            Self::media_smoke_action_document_point(scene, kind, action_id, width)?;
        let max_scroll = (scene.content_height - height as f32).max(0.0);
        self.scroll_y = (document_y - CAPTURE_TARGET_TOP_MARGIN).clamp(0.0, max_scroll);
        self.frame_cache = None;
        Ok(())
    }

    pub(super) fn host_action_pointer_for_window_smoke(
        &self,
        action_id: &str,
        width: usize,
        height: usize,
    ) -> Result<StorybookPointer, StorybookError> {
        let scene = self
            .scene
            .as_ref()
            .ok_or_else(|| "window screenshot smoke scene missing".to_string())?;
        let (document_x, document_y) =
            Self::diagram_smoke_action_document_point(scene, action_id, width)?;
        let area = StorybookPreviewArea::for_window(width, height, self.scroll_y);
        let (x, y) = area.canvas_point_for_document_point(document_x, document_y);
        Ok(StorybookPointer::new(x, y, StorybookMouseButton::Left))
    }

    pub(super) fn host_media_action_pointer_for_window_smoke(
        &self,
        kind: ViewerMediaControlKind,
        action_id: &str,
        width: usize,
        height: usize,
    ) -> Result<StorybookPointer, StorybookError> {
        let scene = self
            .scene
            .as_ref()
            .ok_or_else(|| "window screenshot smoke scene missing".to_string())?;
        let (document_x, document_y) =
            Self::media_smoke_action_document_point(scene, kind, action_id, width)?;
        let area = StorybookPreviewArea::for_window(width, height, self.scroll_y);
        let (x, y) = area.canvas_point_for_document_point(document_x, document_y);
        Ok(StorybookPointer::new(x, y, StorybookMouseButton::Left))
    }

    fn media_smoke_action_document_point(
        scene: &crate::preview::PreviewScene,
        kind: ViewerMediaControlKind,
        action_id: &str,
        width: usize,
    ) -> Result<(f32, f32), StorybookError> {
        StorybookHostActionHits::hits(scene, width)
            .into_iter()
            .find_map(|hit| {
                let action = StorybookMediaHostAction::from_host_action_plan(&hit.action)?
                    .into_viewer_action();
                (action.kind == kind && action.command == action_id).then(|| hit.center_point())
            })
            .ok_or_else(|| {
                format!("window screenshot smoke media action hit missing: {kind:?}:{action_id}")
                    .into()
            })
    }

    fn diagram_smoke_action_document_point(
        scene: &crate::preview::PreviewScene,
        action_id: &str,
        width: usize,
    ) -> Result<(f32, f32), StorybookError> {
        if let Some(point) = StorybookHostActionHits::hits(scene, width)
            .into_iter()
            .find(|hit| Self::is_diagram_smoke_action(&hit.action, action_id))
            .map(|hit| hit.center_point())
        {
            return Ok(point);
        }
        StorybookHostActionRouter::for_window(scene, width)
            .internal_diagram_point_for_action(action_id)
            .ok_or_else(|| {
                format!("window screenshot smoke action hit missing: {action_id}").into()
            })
    }

    fn is_diagram_smoke_action(
        action: &katana_ui_core::render_model::UiHostActionPlan,
        command: &str,
    ) -> bool {
        StorybookMediaHostAction::from_host_action_plan(action)
            .map(StorybookMediaHostAction::into_viewer_action)
            .is_some_and(|action| {
                action.kind == ViewerMediaControlKind::Diagram && action.command == command
            })
    }
}
