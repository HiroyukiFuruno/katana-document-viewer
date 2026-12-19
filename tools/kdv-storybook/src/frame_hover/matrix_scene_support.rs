use super::{FRAME_HEIGHT, FRAME_WIDTH, PREVIEW_HEIGHT};
use crate::canvas::Canvas;
use crate::catalog::StorybookFixture;
use crate::frame::{FrameRenderRequest, StorybookFrameRenderer};
use crate::layout::preview_content_width;
use crate::preview::{PreviewBuilder, PreviewScene};
use crate::preview_theme_bridge::KucThemeBridge;
use crate::sidebar_settings_state::StorybookSettingsState;
use katana_document_viewer::{ViewerInteractionConfig, ViewerViewport};
use katana_ui_core::render_model::UiNode;
use katana_ui_core_storybook::{UiTreeNodeHit, UiTreeRenderArea};
use std::{collections::BTreeSet, io, path::PathBuf};

pub(super) fn build_scene(path: &str) -> Result<PreviewScene, Box<dyn std::error::Error>> {
    PreviewBuilder::default().build(
        &fixture(path),
        ViewerViewport {
            width: preview_content_width(FRAME_WIDTH) as f32,
            height: PREVIEW_HEIGHT,
        },
        true,
        ViewerInteractionConfig::default(),
    )
}

pub(super) fn render(
    path: &str,
    scene: &PreviewScene,
    hovered_node_id: Option<&str>,
    scroll_y: f32,
) -> Canvas {
    let settings_state = StorybookSettingsState::default();
    StorybookFrameRenderer::render(FrameRenderRequest {
        width: FRAME_WIDTH,
        height: FRAME_HEIGHT,
        fixtures: &[fixture(path)],
        selected_index: 0,
        scene: Some(scene),
        scroll_y,
        sidebar_scroll: Default::default(),
        file_tree_state: Default::default(),
        settings_state: &settings_state,
        dark: true,
        interaction: &ViewerInteractionConfig::default(),
        typography: Default::default(),
        last_command_label: "none",
        task_context_menu: None,
        hovered_node_id,
        hovered_action_node_id: None,
        animation_phase: 0,
    })
}

pub(super) fn visible_node_hit_containing_with_index(
    scene: &PreviewScene,
    hit_index: &HoverHitIndex,
    needle: &str,
) -> Result<(UiTreeNodeHit, f32), io::Error> {
    let node_ids = text_node_ids_containing(scene.tree.root(), needle);
    let document_hits = hit_index.document_node_hits_for_ids(&node_ids);
    if let Some(hit) = document_hits.iter().max_by_key(|hit| hit.rect.area()) {
        let refined_scroll_y = hit.rect.y.saturating_sub(120) as f32;
        if let Some(refined_hit) = viewport_node_hit_containing(scene, &node_ids, refined_scroll_y)
        {
            return Ok((refined_hit, refined_scroll_y));
        }
    }
    Err(io::Error::other(format!(
        "missing visible KUC node hit for hover needle={needle} matching_ids={:?} document_hits={:?}",
        node_ids, document_hits
    )))
}

pub(super) struct HoverHitIndex {
    document_hits: Vec<UiTreeNodeHit>,
}

impl HoverHitIndex {
    pub(super) fn new(scene: &PreviewScene) -> Self {
        Self {
            document_hits: KucThemeBridge::document_host_with_typography(
                scene.theme.clone(),
                scene.document_typography,
            )
            .document_node_hits(
                scene.tree.root(),
                UiTreeRenderArea {
                    x: 0,
                    y: 0,
                    width: preview_content_width(FRAME_WIDTH),
                    height: scene.content_height.ceil().max(1.0) as usize,
                    scroll_y: 0.0,
                },
            ),
        }
    }

    fn document_node_hits_for_ids(&self, node_ids: &BTreeSet<String>) -> Vec<UiTreeNodeHit> {
        self.document_hits
            .iter()
            .filter(|hit| hit_matches_node_ids(hit, node_ids))
            .cloned()
            .collect()
    }
}

fn hit_matches_node_ids(hit: &UiTreeNodeHit, node_ids: &BTreeSet<String>) -> bool {
    node_ids.contains(hit.node_id.as_str())
        || hit
            .semantic_node_id
            .as_ref()
            .is_some_and(|node_id| node_ids.contains(node_id.as_str()))
}

pub(super) fn text_node_ids_containing(root: &UiNode, needle: &str) -> BTreeSet<String> {
    let mut node_ids = BTreeSet::new();
    collect_text_node_ids_containing(root, needle, &mut node_ids);
    node_ids
}

fn collect_text_node_ids_containing(node: &UiNode, needle: &str, node_ids: &mut BTreeSet<String>) {
    if node_text(node).contains(needle) {
        node_ids.insert(node.id().as_str().to_string());
    }
    for child in node.children() {
        collect_text_node_ids_containing(child, needle, node_ids);
    }
}

fn node_text(node: &UiNode) -> String {
    let mut text = node.props().label.clone();
    for span in &node.props().text.spans {
        text.push_str(&span.text);
    }
    text
}

fn viewport_node_hit_containing(
    scene: &PreviewScene,
    node_ids: &BTreeSet<String>,
    scroll_y: f32,
) -> Option<UiTreeNodeHit> {
    let scroll_offset = scroll_y.round().max(0.0) as usize;
    let hits = KucThemeBridge::document_host_with_typography(
        scene.theme.clone(),
        scene.document_typography,
    )
    .viewport_node_hits(
        scene.tree.root(),
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: preview_content_width(FRAME_WIDTH),
            height: PREVIEW_HEIGHT as usize,
            scroll_y,
        },
    );
    let hover_node_ids = hits
        .iter()
        .filter(|hit| node_ids.contains(hit.node_id.as_str()))
        .map(|hit| resolved_hover_node_id(hit).as_str().to_string())
        .collect::<BTreeSet<_>>();
    hits.into_iter()
        .filter(|hit| hover_node_ids.contains(resolved_hover_node_id(hit).as_str()))
        .map(|mut hit| {
            hit.rect.y = hit.rect.y.saturating_add(scroll_offset);
            hit.node_id = resolved_hover_node_id(&hit);
            hit
        })
        .max_by_key(|hit| hit.rect.area())
}

fn resolved_hover_node_id(hit: &UiTreeNodeHit) -> katana_ui_core::render_model::UiNodeId {
    hit.semantic_node_id
        .clone()
        .unwrap_or_else(|| hit.node_id.clone())
}

pub(super) fn fixture(path: &str) -> StorybookFixture {
    StorybookFixture {
        label: path.to_string(),
        path: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!("../../assets/fixtures/{path}")),
    }
}
