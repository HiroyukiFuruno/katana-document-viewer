use super::StorybookWindow;
use crate::layout::preview_viewport_height;
use crate::sidebar_settings_task_change::StorybookTaskStateChangeInput;
use crate::window_host_event::StorybookHostEvent;
use katana_document_viewer::{
    CopyTextCommand, CopyTextSource, DiagramControlCommand, HostCommand, ImageControlAction,
    ImageControlCommand, SlideshowCommand, ViewerCommand, ViewerMode, ViewerScrollCommand,
    ViewerStateEngine, ViewerTarget, ViewerTaskControlTarget, ViewerTaskState,
};

impl StorybookWindow {
    pub(super) fn apply_viewer_command(&mut self, command: &ViewerCommand) -> bool {
        match command {
            ViewerCommand::ScrollToHeading(scroll) => self.apply_scroll_command(scroll),
            ViewerCommand::Link(link) => self.apply_link_command(&link.uri),
            ViewerCommand::Task(task) => {
                self.apply_task_state_command(&task.target, task.task_target.as_ref(), task.state)
            }
            ViewerCommand::Diagram(diagram) => self.apply_diagram_command(diagram),
            ViewerCommand::Image(image) => self.apply_image_command(image),
            ViewerCommand::Slideshow(slideshow) => self.apply_slideshow_command(slideshow),
            ViewerCommand::Host(host) => self.apply_host_command(host),
            _ => false,
        }
    }

    fn apply_scroll_command(&mut self, command: &ViewerScrollCommand) -> bool {
        let window_height = self
            .frame_size
            .map_or(self.args.height, |(_, height)| height);
        let viewport_height = preview_viewport_height(window_height) as f32;
        let max_scroll_y = self.scene.as_ref().map_or(command.target.rect.y, |scene| {
            (scene.content_height - viewport_height).max(0.0)
        });
        self.scroll_y = command.target.rect.y.min(max_scroll_y).max(0.0);
        true
    }

    fn apply_link_command(&mut self, uri: &str) -> bool {
        if uri.starts_with('#')
            && let Some(target) = self
                .scene
                .as_ref()
                .and_then(|scene| scene.target_for_internal_anchor(uri))
        {
            let viewport_height = self
                .frame_size
                .map_or(self.args.height, |(_, height)| height);
            let max_scroll_y = self.scene.as_ref().map_or(target.rect.y, |scene| {
                (scene.content_height - preview_viewport_height(viewport_height) as f32).max(0.0)
            });
            self.scroll_y = target.rect.y.min(max_scroll_y).max(0.0);
            return true;
        }
        self.last_command_label = format!("open-uri:{uri}");
        true
    }

    fn apply_image_command(&mut self, command: &ImageControlCommand) -> bool {
        match command.action {
            ImageControlAction::ZoomIn | ImageControlAction::ZoomOut | ImageControlAction::Fit => {
                let key = command.target.node_id.0.clone();
                let current = self.image_viewports.get(&key).copied().unwrap_or_default();
                let next = ViewerStateEngine::apply_image_command(current, command);
                self.image_viewports.insert(key, next);
                self.invalidate_lazy_scene(false);
            }
            ImageControlAction::Copy
            | ImageControlAction::Open
            | ImageControlAction::RevealInOs => {
                self.last_command_label = format!("image:{}", image_action_label(command.action));
            }
        }
        true
    }

    fn apply_host_command(&mut self, command: &HostCommand) -> bool {
        match command {
            HostCommand::CopyText(copy) => self.apply_copy_text_command(copy),
            HostCommand::OpenUri(uri) => {
                self.last_command_label = format!("open-uri:{uri}");
                true
            }
            HostCommand::RevealPath(path) => {
                self.last_command_label = format!("reveal-path:{path}");
                true
            }
        }
    }

    fn apply_copy_text_command(&mut self, command: &CopyTextCommand) -> bool {
        if let Err(error) = write_clipboard_text(&command.text) {
            eprintln!("[kdv-storybook] clipboard write failed: {error}");
            return false;
        }
        self.last_command_label = "host".to_string();
        if command.source == CopyTextSource::Code {
            self.copied_code_node_ids
                .insert(command.target.node_id.0.clone());
            self.invalidate_lazy_scene_preserving_asset_job();
        }
        true
    }

    fn apply_diagram_command(&mut self, command: &DiagramControlCommand) -> bool {
        let Some(target) = diagram_target(command) else {
            return false;
        };
        let key = target.node_id.0.clone();
        let current = self
            .diagram_viewports
            .get(&key)
            .copied()
            .unwrap_or_default();
        let next = ViewerStateEngine::apply_diagram_command(current, command);
        self.diagram_viewports.insert(key, next);
        if command.requires_host_propagation() {
            self.host_events
                .push(StorybookHostEvent::DiagramFullscreen {
                    node_id: target.node_id.0.clone(),
                    open: next.fullscreen_open,
                });
        }
        if self.current_scene_has_resolved_assets() {
            self.invalidate_loaded_scene();
        } else {
            self.invalidate_lazy_scene_preserving_asset_job();
        }
        true
    }
}

fn diagram_target(command: &DiagramControlCommand) -> Option<&ViewerTarget> {
    match command {
        DiagramControlCommand::FullscreenOpen(target)
        | DiagramControlCommand::FullscreenClose(target)
        | DiagramControlCommand::Reset(target)
        | DiagramControlCommand::TrackpadHelp(target) => Some(target),
        DiagramControlCommand::Pan(pan) => Some(&pan.target),
        DiagramControlCommand::Zoom(zoom) => Some(&zoom.target),
    }
}

fn source_task_state(source: &str) -> Option<ViewerTaskState> {
    [
        ViewerTaskState::Empty,
        ViewerTaskState::Done,
        ViewerTaskState::Progress,
        ViewerTaskState::Blocked,
    ]
    .into_iter()
    .find(|state| source.contains(state.marker()))
}

fn image_action_label(action: ImageControlAction) -> &'static str {
    match action {
        ImageControlAction::Copy => "copy",
        ImageControlAction::Open => "open",
        ImageControlAction::Fit => "fit",
        ImageControlAction::RevealInOs => "reveal-in-os",
        ImageControlAction::ZoomIn => "zoom-in",
        ImageControlAction::ZoomOut => "zoom-out",
    }
}

#[cfg(test)]
#[path = "window_command/tests.rs"]
mod tests;

pub(super) use clipboard::{read_clipboard_text, write_clipboard_text};

#[path = "window_command/clipboard.rs"]
mod clipboard;
#[path = "window_command/slideshow.rs"]
mod slideshow;
#[path = "window_command/tasks.rs"]
mod tasks;
