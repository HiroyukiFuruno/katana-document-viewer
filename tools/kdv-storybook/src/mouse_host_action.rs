use crate::preview::PreviewScene;
use katana_document_viewer::ViewerTarget;
use katana_ui_core_storybook::{UiTreeHostActionHit, UiTreeNodeHit};
use std::sync::Arc;

pub(crate) struct StorybookHostActionHits;

pub(crate) struct StorybookHostActionRouter<'a> {
    pub(super) scene: &'a PreviewScene,
    pub(super) hits: Arc<Vec<UiTreeHostActionHit>>,
    pub(super) node_hits: Vec<UiTreeNodeHit>,
}

pub(in crate::mouse) struct StorybookResolvedHostActionHit<'a> {
    pub(super) hit: UiTreeHostActionHit,
    pub(super) target: &'a ViewerTarget,
}

#[path = "mouse_host_action_hits_cache.rs"]
mod hits_cache;
#[path = "mouse_host_action_router.rs"]
mod router;
#[path = "mouse_host_action_router_targets.rs"]
mod router_targets;
#[path = "mouse_host_action_viewport.rs"]
mod viewport;
