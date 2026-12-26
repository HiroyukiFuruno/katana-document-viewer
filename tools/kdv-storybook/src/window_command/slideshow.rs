use super::{SlideshowCommand, StorybookWindow, ViewerMode, preview_viewport_height};

impl StorybookWindow {
    pub(super) fn apply_slideshow_command(&mut self, command: &SlideshowCommand) -> bool {
        match command {
            SlideshowCommand::PreviousPage => self.apply_slideshow_page_delta(-1),
            SlideshowCommand::NextPage => self.apply_slideshow_page_delta(1),
            SlideshowCommand::UpdateSettings(_) => false,
            SlideshowCommand::Close => {
                if self.mode != ViewerMode::Slideshow {
                    return false;
                }
                self.mode = ViewerMode::Document;
                self.scroll_y = 0.0;
                self.last_command_label = "slideshow".to_string();
                self.invalidate_lazy_scene(false);
                true
            }
        }
    }

    fn apply_slideshow_page_delta(&mut self, delta: isize) -> bool {
        if self.mode != ViewerMode::Slideshow {
            return false;
        }
        let Some(scene) = self.scene.as_ref() else {
            return false;
        };
        let window_height = self
            .frame_size
            .map_or(self.args.height, |(_, height)| height);
        let viewport_height = preview_viewport_height(window_height) as f32;
        let current = scene.slideshow_current_page as isize;
        let max_page = scene.slideshow_max_page as isize;
        let next_page = (current + delta).clamp(0, max_page) as usize;
        if next_page == scene.slideshow_current_page {
            return false;
        }
        self.scroll_y = next_page as f32 * viewport_height;
        self.last_command_label = "slideshow".to_string();
        self.apply_slideshow_page_scroll(viewport_height);
        true
    }
}
