use super::{
    DiagramControlCommand, DiagramPanCommand, DiagramPanSource, DiagramZoomCommand,
    DiagramZoomSource, StorybookMouseButton, StorybookWindow, ViewerCommand, ViewerTarget,
    ViewerVector,
};

impl StorybookWindow {
    pub(in crate::window) fn fullscreen_diagram_active(&self) -> bool {
        self.diagram_viewports
            .values()
            .any(|state| state.fullscreen_open)
    }

    pub(in crate::window) fn update_fullscreen_diagram_drag(
        &mut self,
        left_down: bool,
        pointer: Option<(f32, f32)>,
        pressed: Option<StorybookMouseButton>,
    ) -> bool {
        if !left_down || !self.fullscreen_diagram_active() {
            self.fullscreen_diagram_drag_previous = None;
            return false;
        }
        let Some(current) = pointer else {
            self.fullscreen_diagram_drag_previous = None;
            return false;
        };
        let previous = self.fullscreen_diagram_drag_previous.replace(current);
        if pressed == Some(StorybookMouseButton::Left) {
            return false;
        }
        let Some(previous) = previous else {
            return false;
        };
        self.apply_fullscreen_diagram_drag(ViewerVector {
            x: current.0 - previous.0,
            y: current.1 - previous.1,
        })
    }

    pub(in crate::window) fn apply_fullscreen_diagram_drag(&mut self, delta: ViewerVector) -> bool {
        self.apply_fullscreen_diagram_pan(delta, DiagramPanSource::Drag)
    }

    pub(in crate::window) fn apply_fullscreen_diagram_smooth_scroll(
        &mut self,
        delta: ViewerVector,
    ) -> bool {
        self.apply_fullscreen_diagram_pan(delta, DiagramPanSource::SmoothScroll)
    }

    pub(in crate::window) fn apply_fullscreen_diagram_trackpad_zoom(
        &mut self,
        multiplier: f32,
    ) -> bool {
        if multiplier <= 0.0 {
            return false;
        }
        let Some(target) = self.fullscreen_diagram_target() else {
            return false;
        };
        self.apply_viewer_command(&ViewerCommand::Diagram(DiagramControlCommand::Zoom(
            DiagramZoomCommand {
                target,
                multiplier,
                source: DiagramZoomSource::Trackpad,
            },
        )))
    }

    fn apply_fullscreen_diagram_pan(
        &mut self,
        delta: ViewerVector,
        source: DiagramPanSource,
    ) -> bool {
        if delta.x == 0.0 && delta.y == 0.0 {
            return false;
        }
        let Some(target) = self.fullscreen_diagram_target() else {
            return false;
        };
        self.apply_viewer_command(&ViewerCommand::Diagram(DiagramControlCommand::Pan(
            DiagramPanCommand {
                target,
                delta,
                source,
            },
        )))
    }

    fn fullscreen_diagram_target(&self) -> Option<ViewerTarget> {
        let scene = self.scene.as_ref()?;
        self.diagram_viewports
            .iter()
            .find(|(_, state)| state.fullscreen_open)
            .and_then(|(node_id, _)| scene.target_for_node_id(node_id))
            .cloned()
    }
}
