use super::mouse_host_action::{StorybookHostActionHits, StorybookHostActionRouter};
use super::mouse_media::StorybookMediaMouse;
use super::mouse_task::StorybookTaskMouse;
use super::{DocumentPoint, StorybookMouse, StorybookMouseButton, StorybookPointer};
use crate::layout::StorybookPreviewArea;
use crate::preview::PreviewScene;
use katana_document_viewer::{ViewerCommand, ViewerCommandFactory, ViewerMode};
use katana_ui_core::render_model::UiTextSpanAction;

impl StorybookMouse {
    pub(crate) fn command_for_click(
        scene: &PreviewScene,
        scroll_y: f32,
        pointer: StorybookPointer,
        window_width: usize,
        window_height: usize,
    ) -> Option<ViewerCommand> {
        if pointer.button == StorybookMouseButton::Left
            && let Some(command) = Self::slideshow_viewport_command(
                scene,
                scroll_y,
                pointer,
                window_width,
                window_height,
            )
        {
            return Some(command);
        }
        let point = DocumentPoint::from_scene_pointer(
            scene,
            pointer,
            scroll_y,
            window_width,
            window_height,
        )?;
        let router = if scene.fullscreen_diagram_active() || scene.mode == ViewerMode::Document {
            StorybookHostActionRouter::for_window_with_scroll(
                scene,
                window_width,
                window_height,
                scroll_y,
            )
        } else {
            StorybookHostActionRouter::for_window(scene, window_width)
        };
        if let Some(command) = StorybookTaskMouse::command(scene, point, pointer.button, &router) {
            return Some(command);
        }
        if pointer.button != StorybookMouseButton::Left {
            return None;
        }
        if let Some(command) = Self::slideshow_command(point, &router) {
            return Some(command);
        }
        if let Some(command) = StorybookMediaMouse::command(scene, point, &router) {
            return Some(command);
        }
        Self::link_command(point, &router)
    }

    pub(crate) fn command_label(command: &ViewerCommand) -> &'static str {
        match command {
            ViewerCommand::Link(_) => "link",
            ViewerCommand::Task(_) => "task",
            ViewerCommand::Image(_) => "image",
            ViewerCommand::Diagram(command) if command.requires_host_propagation() => {
                "diagram:fullscreen"
            }
            ViewerCommand::Diagram(_) => "diagram",
            ViewerCommand::Search(_) => "search",
            ViewerCommand::Slideshow(_) => "slideshow",
            ViewerCommand::ScrollToHeading(_) => "toc",
            ViewerCommand::Host(_) => "host",
            ViewerCommand::Document(_) => "document",
        }
    }

    fn link_command(
        point: DocumentPoint,
        router: &StorybookHostActionRouter,
    ) -> Option<ViewerCommand> {
        router.resolved_hits_at(point).find_map(|hit| {
            let UiTextSpanAction::OpenLink { target } = hit.hit().action.text_span_action()? else {
                return None;
            };
            if target.starts_with('#')
                && let Some(anchor_target) = router.scene_target_for_internal_anchor(&target)
            {
                return Some(ViewerCommandFactory::scroll_to_target(
                    anchor_target.clone(),
                ));
            }
            Some(ViewerCommandFactory::open_link(
                hit.target().clone(),
                target,
            ))
        })
    }

    fn slideshow_command(
        point: DocumentPoint,
        router: &StorybookHostActionRouter,
    ) -> Option<ViewerCommand> {
        router.hits_at(point).find_map(|hit| {
            ViewerCommandFactory::slideshow_control_from_host_action(hit.action.action_id.as_str())
        })
    }

    fn slideshow_viewport_command(
        scene: &PreviewScene,
        scroll_y: f32,
        pointer: StorybookPointer,
        window_width: usize,
        window_height: usize,
    ) -> Option<ViewerCommand> {
        if scene.mode != ViewerMode::Slideshow {
            return None;
        }
        let area = StorybookPreviewArea::for_window(window_width, window_height, 0.0);
        let (x, y) = area.document_point(pointer.x, pointer.y)?;
        let hits = StorybookHostActionHits::viewport_hits_for_preview_width(
            scene,
            area.width,
            area.height,
            scroll_y,
        );
        katana_ui_core_storybook::UiTreeSurfaceHost::hits_at(hits.as_slice(), x, y)
            .into_iter()
            .find_map(|hit| {
                ViewerCommandFactory::slideshow_control_from_host_action(
                    hit.action.action_id.as_str(),
                )
            })
    }
}
