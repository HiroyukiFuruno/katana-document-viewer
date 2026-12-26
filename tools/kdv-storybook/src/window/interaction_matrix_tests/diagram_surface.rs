use super::*;

pub(super) fn only_diagram_viewport(
    storybook: &super::super::StorybookWindow,
) -> Result<DiagramViewportState, std::io::Error> {
    let mut values = storybook.diagram_viewports.values();
    let Some(value) = values.next().copied() else {
        return Err(std::io::Error::other("diagram viewport missing"));
    };
    if values.next().is_some() {
        return Err(std::io::Error::other("multiple diagram viewports"));
    }
    Ok(value)
}

pub(super) fn pointer_for_first_diagram_body(
    scene: &PreviewScene,
) -> Result<PointerHit, std::io::Error> {
    let Some(node_id) = scene.diagram_node_ids.iter().next() else {
        return Err(std::io::Error::other("diagram node id missing"));
    };
    let Some(target) = scene.target_for_node_id(node_id) else {
        return Err(std::io::Error::other("diagram target missing"));
    };
    let document_x = target.rect.x + target.rect.width * 0.5;
    let document_y = target.rect.y + target.rect.height * 0.5;
    let scroll_y = (document_y - 120.0).max(0.0);
    let area = StorybookPreviewArea::for_window(WINDOW_WIDTH, WINDOW_HEIGHT, scroll_y);
    let (x, y) = area.canvas_point_for_document_point(document_x, document_y);
    Ok(PointerHit {
        pointer: StorybookPointer::new(x, y, StorybookMouseButton::Left),
        scroll_y,
    })
}

pub(super) fn pointer_for_first_visible_diagram_body(
    scene: &PreviewScene,
    scroll_y: f32,
) -> Result<PointerHit, std::io::Error> {
    let (_, node_hits) = KucThemeBridge::document_host(scene.theme.clone(), scene.typography)
        .viewport_interaction_hits(
            scene.tree.root(),
            katana_ui_core_storybook::UiTreeRenderArea {
                x: 0,
                y: 0,
                width: preview_content_width(WINDOW_WIDTH),
                height: preview_viewport_height(WINDOW_HEIGHT),
                scroll_y: render_scroll_delta_for_scene(scene, scroll_y),
            },
        );
    let hit = node_hits
        .into_iter()
        .filter(|hit| diagram_hit_matches_scene(scene, hit))
        .max_by_key(|hit| hit.rect.area())
        .ok_or_else(|| std::io::Error::other("visible diagram KUC hit missing"))?;
    let (viewport_x, viewport_y) = hit.rect.center_point();
    let document_y = viewport_y + DocumentPoint::effective_scroll_y(scene, scroll_y);
    let area = StorybookPreviewArea::for_window(WINDOW_WIDTH, WINDOW_HEIGHT, scroll_y);
    let (x, y) = area.canvas_point_for_document_point(viewport_x, document_y);
    Ok(PointerHit {
        pointer: StorybookPointer::new(x, y, StorybookMouseButton::Left),
        scroll_y,
    })
}

pub(super) fn render_scroll_delta_for_scene(scene: &PreviewScene, scroll_y: f32) -> f32 {
    let tree_offset = scene.tree.root().props().scroll_area.offset_y as f32;
    (scroll_y - tree_offset).max(0.0)
}

pub(super) fn diagram_hit_matches_scene(
    scene: &PreviewScene,
    hit: &katana_ui_core_storybook::UiTreeNodeHit,
) -> bool {
    scene.diagram_node_ids.contains(hit.node_id.as_str())
        || hit
            .semantic_node_id
            .as_ref()
            .is_some_and(|node_id| scene.diagram_node_ids.contains(node_id.as_str()))
}

pub(super) fn reset_only_diagram_viewport_for_fullscreen_overlay(
    storybook: &mut super::super::StorybookWindow,
) -> Result<(), std::io::Error> {
    let mut values = storybook.diagram_viewports.values_mut();
    let Some(value) = values.next() else {
        return Err(std::io::Error::other("diagram viewport missing"));
    };
    if values.next().is_some() {
        return Err(std::io::Error::other("multiple diagram viewports"));
    }
    *value = DiagramViewportState {
        fullscreen_open: true,
        ..DiagramViewportState::default()
    };
    Ok(())
}
