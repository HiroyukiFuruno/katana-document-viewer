use super::{
    DocumentPoint, StorybookDocumentInteractionSurfaceCache, StorybookHostActionHits,
    StorybookHoverState, StorybookMouseCursor, StorybookWindow, UiCursor,
};

impl StorybookWindow {
    pub(crate) fn update_document_hover_for_canvas_point(
        &mut self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
    ) -> bool {
        let next = self.cached_document_hover_state_for_canvas_point(x, y, width, height);
        self.apply_document_hover_state(next)
    }

    pub(super) fn cached_document_hover_state_for_canvas_point(
        &mut self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
    ) -> StorybookHoverState {
        let Some(point) = self.document_point_for_canvas_point(x, y, width, height) else {
            return StorybookHoverState::default();
        };
        self.ensure_document_interaction_surface_cache(width, height);
        let Some(scene) = self.scene.as_ref() else {
            return StorybookHoverState::default();
        };
        let Some(cache) = self.document_interaction_surface_cache.as_ref() else {
            return self.document_hover_state_for_scene(scene, x, y, width, height);
        };
        let mut state = StorybookMouseCursor::hover_state_for_cached_hits(
            scene,
            point,
            cache.hits.as_slice(),
            &cache.node_hits,
        );
        if !self.interaction.hover_highlight_enabled {
            state.hovered_node_id = None;
        }
        state
    }

    fn document_point_for_canvas_point(
        &self,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
    ) -> Option<DocumentPoint> {
        DocumentPoint::from_scene_position(self.scene.as_ref()?, x, y, self.scroll_y, width, height)
    }

    fn ensure_document_interaction_surface_cache(&mut self, width: usize, height: usize) {
        let Some(scene) = self.scene.as_ref() else {
            self.document_interaction_surface_cache = None;
            return;
        };
        if self
            .document_interaction_surface_cache
            .as_ref()
            .is_some_and(|cache| cache.matches(width, height, self.scroll_y, scene))
        {
            return;
        }
        let preview_width = StorybookHostActionHits::interaction_width(scene, width);
        let preview_height = StorybookHostActionHits::interaction_height(scene, height);
        let (hits, node_hits) =
            StorybookHostActionHits::viewport_interaction_hits_for_preview_width(
                scene,
                preview_width,
                preview_height,
                self.scroll_y,
            );
        self.document_interaction_surface_cache =
            Some(StorybookDocumentInteractionSurfaceCache::new(
                width,
                height,
                self.scroll_y,
                scene,
                hits,
                node_hits,
            ));
    }

    pub(super) fn document_hover_state_for_scene(
        &self,
        scene: &crate::preview::PreviewScene,
        x: f32,
        y: f32,
        width: usize,
        height: usize,
    ) -> StorybookHoverState {
        let mut state =
            StorybookMouseCursor::hover_state_for_hover(scene, self.scroll_y, x, y, width, height);
        if !self.interaction.hover_highlight_enabled {
            state.hovered_node_id = None;
        }
        state
    }

    pub(super) fn apply_document_hover_state(&mut self, next: StorybookHoverState) -> bool {
        self.document_cursor = next.cursor;
        if self.hovered_node_id == next.hovered_node_id
            && self.hovered_action_node_id == next.hovered_action_node_id
        {
            return false;
        }
        self.hovered_node_id = next.hovered_node_id;
        self.hovered_action_node_id = next.hovered_action_node_id;
        true
    }

    pub(crate) fn clear_document_hover_state(&mut self) -> bool {
        self.document_cursor = UiCursor::Default;
        if self.hovered_node_id.is_none() && self.hovered_action_node_id.is_none() {
            return false;
        }
        self.hovered_node_id = None;
        self.hovered_action_node_id = None;
        true
    }
}
