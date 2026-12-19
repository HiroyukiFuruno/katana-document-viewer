use super::super::mouse_host_action::StorybookHostActionHits;
use super::super::mouse_test_support::{WINDOW_HEIGHT, WINDOW_WIDTH};
use super::super::{StorybookMouseButton, StorybookPointer};
use crate::layout::StorybookPreviewArea;
use crate::media_host_action::StorybookMediaHostAction;
use katana_ui_core::render_model::{UiTaskMarker, UiTextSpanAction};
use katana_ui_core_storybook::UiTreeHostActionHit;

pub(super) struct CanvasPointer {
    pub(super) pointer: StorybookPointer,
    pub(super) scroll_y: f32,
}

impl CanvasPointer {
    pub(super) fn from_hit_rect_center(hit: &UiTreeHostActionHit) -> Self {
        let (document_x, document_y) = hit.center_point();
        Self::from_document_point(document_x, document_y, (document_y - 120.0).max(0.0))
    }

    pub(super) fn from_hit_rect_center_with_scroll(
        hit: &UiTreeHostActionHit,
        scroll_y: f32,
    ) -> Self {
        let (document_x, document_y) = hit.center_point();
        Self::from_document_point(document_x, document_y, scroll_y)
    }

    fn from_document_point(document_x: f32, document_y: f32, scroll_y: f32) -> Self {
        let area = StorybookPreviewArea::for_window(WINDOW_WIDTH, WINDOW_HEIGHT, scroll_y);
        let (x, y) = area.canvas_point_for_document_point(document_x, document_y);
        Self {
            pointer: StorybookPointer::new(x, y, StorybookMouseButton::Left),
            scroll_y,
        }
    }
}

pub(super) fn hit_for_link_label(
    scene: &crate::preview::PreviewScene,
    label: &str,
) -> Result<UiTreeHostActionHit, Box<dyn std::error::Error>> {
    hit_for(scene, |hit| {
        matches!(
            hit.action.text_span_action(),
            Some(UiTextSpanAction::OpenLink { .. })
        ) && hit.action.label == label
    })
}

pub(super) fn hit_for_task_marker(
    scene: &crate::preview::PreviewScene,
    marker: &str,
) -> Result<UiTreeHostActionHit, Box<dyn std::error::Error>> {
    let expected_marker = UiTaskMarker::from_marker(marker)
        .ok_or_else(|| std::io::Error::other("unsupported task marker"))?;
    hit_for(scene, |hit| {
        hit.action
            .task_control_action_from_root(scene.tree.root())
            .is_some_and(|action| action.current_marker == expected_marker)
    })
}

pub(super) fn hit_for_media_action(
    scene: &crate::preview::PreviewScene,
    action_id: &str,
) -> Result<UiTreeHostActionHit, Box<dyn std::error::Error>> {
    hit_for(scene, |hit| {
        StorybookMediaHostAction::from_host_action_plan(&hit.action)
            .map(|action| action.into_viewer_action())
            .is_some_and(|action| action.command == action_id)
    })
}

pub(super) fn hit_for_accordion(
    scene: &crate::preview::PreviewScene,
) -> Result<UiTreeHostActionHit, Box<dyn std::error::Error>> {
    hit_for(scene, |hit| {
        matches!(
            hit.action.text_span_action(),
            Some(UiTextSpanAction::ToggleAccordion { .. })
        )
    })
}

pub(super) fn hit_for(
    scene: &crate::preview::PreviewScene,
    predicate: impl Fn(&UiTreeHostActionHit) -> bool,
) -> Result<UiTreeHostActionHit, Box<dyn std::error::Error>> {
    StorybookHostActionHits::hits(scene, WINDOW_WIDTH)
        .into_iter()
        .find(predicate)
        .ok_or_else(|| std::io::Error::other("missing KUC host action hit").into())
}
