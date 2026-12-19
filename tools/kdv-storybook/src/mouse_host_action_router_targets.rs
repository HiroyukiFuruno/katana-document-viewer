use super::{StorybookHostActionRouter, StorybookResolvedHostActionHit};
use crate::KucDiagramControlResolver;
use crate::mouse::DocumentPoint;
use katana_document_viewer::{ViewerMediaControlAction, ViewerRect, ViewerTarget};
use katana_ui_core::render_model::UiNodeId;

impl<'a> StorybookHostActionRouter<'a> {
    pub(crate) fn diagram_target_at(&self, point: DocumentPoint) -> Option<&'a ViewerTarget> {
        if self.internal_diagram_action_at(point).is_some() || self.hits_at(point).next().is_some()
        {
            return None;
        }
        let target = self.interaction_target_at(point)?;
        target
            .semantic_node_id
            .as_ref()
            .and_then(|node_id| self.diagram_target_for_node_id(node_id.as_str()))
            .or_else(|| self.diagram_target_for_node_id(target.node_id.as_str()))
    }

    fn diagram_target_for_node_id(&self, node_id: &str) -> Option<&'a ViewerTarget> {
        if !self.scene.diagram_node_ids.contains(node_id) {
            return None;
        }
        self.target_for_node_id(node_id)
    }

    pub(in crate::mouse) fn resolved_hits_at(
        &self,
        point: DocumentPoint,
    ) -> impl Iterator<Item = StorybookResolvedHostActionHit<'a>> + '_ {
        self.hits_at(point)
            .filter_map(|hit| self.resolve_hit_target(hit))
    }

    pub(in crate::mouse) fn resolve_hit_target(
        &self,
        hit: katana_ui_core_storybook::UiTreeHostActionHit,
    ) -> Option<StorybookResolvedHostActionHit<'a>> {
        let node_id = hit.action.target.clone();
        self.resolve_hit_target_for_node_id(node_id.as_str(), hit)
    }

    pub(in crate::mouse) fn resolve_hit_target_for_node_id(
        &self,
        node_id: &str,
        hit: katana_ui_core_storybook::UiTreeHostActionHit,
    ) -> Option<StorybookResolvedHostActionHit<'a>> {
        let target = self.target_for_node_id(node_id)?;
        Some(StorybookResolvedHostActionHit { hit, target })
    }

    pub(in crate::mouse) fn target_for_node_id(&self, node_id: &str) -> Option<&'a ViewerTarget> {
        self.scene.target_for_node_id(node_id)
    }

    pub(in crate::mouse) fn scene_target_for_internal_anchor(
        &self,
        anchor: &str,
    ) -> Option<&'a ViewerTarget> {
        self.scene.target_for_internal_anchor(anchor)
    }

    pub(in crate::mouse) fn internal_diagram_action_at(
        &self,
        point: DocumentPoint,
    ) -> Option<ViewerMediaControlAction> {
        KucDiagramControlResolver::internal_action_at(
            self.scene.tree.root(),
            &self.node_hits,
            point.x,
            point.y,
        )
    }

    pub(in crate::mouse) fn internal_diagram_node_id_at(
        &self,
        point: DocumentPoint,
    ) -> Option<UiNodeId> {
        KucDiagramControlResolver::internal_control_node_id_at(
            self.scene.tree.root(),
            &self.node_hits,
            point.x,
            point.y,
        )
    }

    pub(crate) fn internal_diagram_point_for_action(&self, action: &str) -> Option<(f32, f32)> {
        self.node_hits.iter().find_map(|hit| {
            let resolved = KucDiagramControlResolver::internal_action_for_node(
                self.scene.tree.root(),
                &hit.node_id,
            )?;
            if resolved.command != action {
                return None;
            }
            Some(hit.rect.center_point())
        })
    }
}

impl StorybookResolvedHostActionHit<'_> {
    pub(in crate::mouse) fn hit(&self) -> &katana_ui_core_storybook::UiTreeHostActionHit {
        &self.hit
    }

    pub(in crate::mouse) fn target(&self) -> &ViewerTarget {
        self.target
    }

    pub(in crate::mouse) fn hit_rect(&self) -> ViewerRect {
        ViewerRect {
            x: self.hit.rect.x as f32,
            y: self.hit.rect.y as f32,
            width: self.hit.rect.width as f32,
            height: self.hit.rect.height as f32,
        }
    }
}
