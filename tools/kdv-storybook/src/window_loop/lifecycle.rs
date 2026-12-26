use super::{
    Key, ScaleMode, StorybookError, StorybookHostEvent, StorybookWindow, TITLE, ViewerMode, Window,
    WindowOptions, interactive_window_size,
};

impl StorybookWindow {
    pub(super) fn apply_host_window_events(&mut self, _window: &mut Window) -> bool {
        self.drain_diagram_fullscreen_events()
    }

    pub(crate) fn drain_diagram_fullscreen_events(&mut self) -> bool {
        let events = std::mem::take(&mut self.host_events);
        let mut consumed = false;
        for event in events {
            let StorybookHostEvent::DiagramFullscreen { .. } = event;
            consumed = true;
        }
        consumed
    }

    pub(in crate::window) fn update_loading_animation(&mut self, asset_pending: bool) -> bool {
        if !asset_pending {
            let changed = self.animation_phase != 0;
            self.animation_phase = 0;
            return changed;
        }
        self.animation_phase = self.animation_phase.wrapping_add(1);
        true
    }

    pub(super) fn should_continue(&self, window: &Window, frame_index: usize) -> bool {
        let inside_frame_limit = self.args.frames == 0 || frame_index < self.args.frames;
        window.is_open()
            && self.escape_keeps_window_open(window.is_key_down(Key::Escape))
            && inside_frame_limit
    }

    pub(in crate::window) fn escape_keeps_window_open(&self, escape_down: bool) -> bool {
        self.mode == ViewerMode::Slideshow || !escape_down
    }

    pub(super) fn create_window(&self) -> Result<Window, minifb::Error> {
        let (width, height) = interactive_window_size(self.args.width, self.args.height);
        Window::new(
            TITLE,
            width,
            height,
            WindowOptions {
                resize: true,
                scale_mode: ScaleMode::AspectRatioStretch,
                use_gpu: minifb::UseGPU::Disabled,
                ..WindowOptions::default()
            },
        )
    }

    pub(in crate::window) fn update_frame_size(&mut self, width: usize, height: usize) -> bool {
        let size = (width, height);
        let changed = self.frame_size.is_some_and(|current| current != size);
        self.frame_size = Some(size);
        if changed {
            self.frame_cache = None;
            self.sidebar_frame_cache.clear();
            self.sidebar_interaction_cache = None;
            self.sidebar_interaction_surface_cache = None;
        }
        changed
    }

    pub(in crate::window) fn scene_refresh_needed(&self, size_changed: bool) -> bool {
        size_changed || self.scene.is_none()
    }

    pub(in crate::window) fn refresh_scene_before_input_if_needed(
        &mut self,
        size_changed: bool,
        width: usize,
        height: usize,
    ) -> Result<bool, StorybookError> {
        if !self.scene_refresh_needed(size_changed) {
            return Ok(false);
        }
        self.update_scene_for_refresh(width, height)?;
        Ok(true)
    }
}
