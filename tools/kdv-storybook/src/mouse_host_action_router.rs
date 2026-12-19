use super::{StorybookHostActionHits, StorybookHostActionRouter};
use crate::mouse::DocumentPoint;
use crate::preview::PreviewScene;
use katana_ui_core_storybook::{
    UiTreeHostActionHit, UiTreeInteractionTarget, UiTreeNodeHit, UiTreeSurfaceHost,
};

impl<'a> StorybookHostActionRouter<'a> {
    pub(crate) fn for_window(scene: &'a PreviewScene, window_width: usize) -> Self {
        let preview_width = StorybookHostActionHits::interaction_width(scene, window_width);
        Self {
            scene,
            hits: StorybookHostActionHits::hits_arc_for_preview_width(scene, preview_width),
            node_hits: Self::node_hits(scene, preview_width),
        }
    }

    pub(crate) fn for_window_with_scroll(
        scene: &'a PreviewScene,
        window_width: usize,
        window_height: usize,
        scroll_y: f32,
    ) -> Self {
        let preview_width = StorybookHostActionHits::interaction_width(scene, window_width);
        let preview_height = StorybookHostActionHits::interaction_height(scene, window_height);
        let (hits, node_hits) =
            StorybookHostActionHits::viewport_interaction_hits_for_preview_width(
                scene,
                preview_width,
                preview_height,
                scroll_y,
            );
        Self {
            scene,
            hits,
            node_hits,
        }
    }

    #[cfg(test)]
    pub(in crate::mouse) fn for_preview_width(
        scene: &'a PreviewScene,
        preview_width: usize,
    ) -> Self {
        Self {
            scene,
            hits: StorybookHostActionHits::hits_arc_for_preview_width(scene, preview_width),
            node_hits: Self::node_hits(scene, preview_width),
        }
    }

    #[cfg(test)]
    pub(in crate::mouse) fn hits(&self) -> &[UiTreeHostActionHit] {
        self.hits.as_slice()
    }

    pub(in crate::mouse) fn hits_at(
        &self,
        point: DocumentPoint,
    ) -> impl Iterator<Item = UiTreeHostActionHit> + '_ {
        UiTreeSurfaceHost::hits_at(self.hits.as_slice(), point.x, point.y).into_iter()
    }

    pub(in crate::mouse) fn cursor_at(
        &self,
        point: DocumentPoint,
    ) -> katana_ui_core::render_model::UiCursor {
        if self.internal_diagram_action_at(point).is_some() {
            return katana_ui_core::render_model::UiCursor::Pointer;
        }
        self.interaction_target_at(point)
            .map(|target| target.cursor)
            .unwrap_or(katana_ui_core::render_model::UiCursor::Default)
    }

    pub(in crate::mouse) fn hovered_action_node_id_at(
        &self,
        point: DocumentPoint,
    ) -> Option<katana_ui_core::render_model::UiNodeId> {
        self.interaction_target_at(point).and_then(|target| {
            if target.action.is_some() {
                return Some(target.hover_node_id());
            }
            None
        })
    }

    pub(in crate::mouse) fn hovered_node_id_at(
        &self,
        point: DocumentPoint,
    ) -> Option<katana_ui_core::render_model::UiNodeId> {
        self.interaction_target_at(point)
            .map(|target| target.hover_node_id())
    }

    pub(in crate::mouse) fn interaction_target_at(
        &self,
        point: DocumentPoint,
    ) -> Option<UiTreeInteractionTarget> {
        UiTreeSurfaceHost::interaction_target_for_hits_at(
            self.hits.as_slice(),
            &self.node_hits,
            point.x,
            point.y,
        )
    }

    fn node_hits(scene: &PreviewScene, preview_width: usize) -> Vec<UiTreeNodeHit> {
        StorybookHostActionHits::node_hits_arc_for_preview_width(scene, preview_width)
            .as_ref()
            .clone()
    }
}
