use super::*;

pub(super) fn hovered_target_node_hit(
    scene: &PreviewScene,
) -> Result<UiTreeNodeHit, std::io::Error> {
    document_node_hits(scene)
        .into_iter()
        .find(|hit| hit.rect.width > 0 && hit.rect.height > 16)
        .ok_or_else(|| std::io::Error::other("missing rendered hover target"))
}

pub(super) fn hovered_node_id_for_hit(
    scene: &PreviewScene,
    hit: &UiTreeNodeHit,
) -> Result<String, std::io::Error> {
    let x = hit.rect.x as f32 + hit.rect.width as f32 / 2.0;
    let y = hit.rect.y as f32 + hit.rect.height as f32 / 2.0;
    UiTreeSurfaceHost::hovered_node_id_at(&document_node_hits(scene), x, y)
        .map(|node_id| node_id.as_str().to_string())
        .ok_or_else(|| std::io::Error::other("missing resolved hovered node id"))
}

pub(super) fn document_node_hits(scene: &PreviewScene) -> Vec<UiTreeNodeHit> {
    KucThemeBridge::document_host(scene.theme.clone(), scene.typography).document_node_hits(
        scene.tree.root(),
        UiTreeRenderArea {
            x: 0,
            y: 0,
            width: preview_content_width(FRAME_WIDTH),
            height: scene.content_height.ceil().max(1.0) as usize,
            scroll_y: 0.0,
        },
    )
}

pub(super) fn render_scroll_delta(scene: &PreviewScene, requested_scroll_y: f32) -> f32 {
    let tree_offset = scene.tree.root().props().scroll_area.offset_y as f32;
    (requested_scroll_y - tree_offset).max(0.0)
}

pub(super) fn action_count(node: &UiNode, action: &str) -> usize {
    usize::from(node.props().interaction.value == action)
        + node
            .children()
            .iter()
            .map(|child| action_count(child, action))
            .sum::<usize>()
}

pub(super) fn diagram_host_action_hit(
    scene: &PreviewScene,
) -> Result<UiTreeHostActionHit, io::Error> {
    let hits =
        StorybookHostActionHits::hits_for_preview_width(scene, preview_content_width(FRAME_WIDTH));
    hits.into_iter()
        .find(|hit| is_diagram_host_action(&hit.action))
        .ok_or_else(|| io::Error::other("missing diagram host action hit"))
}

pub(super) fn is_diagram_host_action(action: &UiHostActionPlan) -> bool {
    StorybookMediaHostAction::from_host_action_plan(action)
        .map(|action| action.into_viewer_action())
        .is_some_and(|action| {
            action.kind == ViewerMediaControlKind::Diagram && action.command == "fullscreen"
        })
}

pub(super) fn assert_host_action_hits_visible(
    path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let scene = FrameInteractionTestSupport::build_scene_with_interaction(
        path,
        ViewerInteractionConfig::default(),
    )?;
    let hits =
        StorybookHostActionHits::hits_for_preview_width(&scene, preview_content_width(FRAME_WIDTH));
    assert!(!hits.is_empty(), "{path} has no host action hit rects");
    let mut canvases = BTreeMap::new();
    for hit in hits {
        let scroll_y = hit_scroll_y(&hit);
        let canvas = canvases.entry(scroll_y).or_insert_with(|| {
            FrameInteractionTestSupport::render_scene_with_hover_and_scroll(
                path,
                &scene,
                "",
                scroll_y as f32,
            )
        });
        assert!(
            non_background_pixels_in_scrolled_hit_rect(canvas, scroll_y, &hit) > 0,
            "{path} host action hit rect has no rendered pixels: action={} payload={} rect=({}, {}, {}, {})",
            hit.action.action_id,
            hit.action.payload,
            hit.rect.x,
            hit.rect.y,
            hit.rect.width,
            hit.rect.height
        );
    }
    Ok(())
}

pub(super) fn non_background_pixels_in_scrolled_hit_rect(
    canvas: &Canvas,
    scroll_y: usize,
    hit: &UiTreeHostActionHit,
) -> usize {
    let background = StorybookPalette::new(true).preview_background();
    let area = StorybookPreviewArea::for_window(FRAME_WIDTH, FRAME_HEIGHT, scroll_y as f32);
    let start_x = area.x.saturating_add(hit.rect.x);
    let visible_y = hit.rect.y.saturating_sub(scroll_y);
    let start_y = area.y.saturating_add(visible_y);
    let end_x = start_x.saturating_add(hit.rect.width).min(canvas.width());
    let end_y = start_y.saturating_add(hit.rect.height).min(canvas.height());
    let mut count = 0usize;
    for y in start_y..end_y {
        for x in start_x..end_x {
            count += usize::from(canvas.pixels()[y * canvas.width() + x] != background);
        }
    }
    count
}
