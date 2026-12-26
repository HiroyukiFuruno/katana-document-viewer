use crate::viewer::types::ViewerMode;

pub struct ViewerModeSwitch;

impl ViewerModeSwitch {
    pub fn document() -> ViewerMode {
        ViewerMode::Document
    }

    pub fn slideshow() -> ViewerMode {
        ViewerMode::Slideshow
    }
}
