use super::*;

pub(super) fn theme_color(
    scene: &crate::preview::PreviewScene,
    token: &str,
) -> Result<u32, std::io::Error> {
    let color = scene
        .theme
        .color(token)
        .ok_or_else(|| std::io::Error::other(format!("missing theme token: {token}")))?;
    Ok(((u32::from(color[0])) << 16) | ((u32::from(color[1])) << 8) | u32::from(color[2]))
}

pub(super) fn color_count(canvas: &crate::canvas::Canvas, color: u32) -> usize {
    canvas
        .pixels()
        .iter()
        .filter(|pixel| **pixel == color)
        .count()
}

pub(super) fn non_color_count_in_radius(
    canvas: &crate::canvas::Canvas,
    color: u32,
    center_x: usize,
    center_y: usize,
    radius: usize,
) -> usize {
    let width = canvas.width();
    let height = canvas.height();
    let min_x = center_x.saturating_sub(radius);
    let min_y = center_y.saturating_sub(radius);
    let max_x = (center_x.saturating_add(radius)).min(width.saturating_sub(1));
    let max_y = (center_y.saturating_add(radius)).min(height.saturating_sub(1));

    let mut count = 0;
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            if canvas.pixels()[y * width + x] != color {
                count += 1;
            }
        }
    }
    count
}

pub(super) fn assert_hover_surface_increased(
    normal: &crate::canvas::Canvas,
    hovered: &crate::canvas::Canvas,
    label: &str,
) {
    let normal_count = color_count(normal, SIDEBAR_TREE_HOVER_BACKGROUND);
    let hovered_count = color_count(hovered, SIDEBAR_TREE_HOVER_BACKGROUND);
    assert!(
        hovered_count > normal_count,
        "window {label} hover must paint block hover surface: normal={normal_count} hovered={hovered_count}"
    );
}

pub(super) fn pointer_for_plain_block(scene: &PreviewScene) -> Result<PointerHit, std::io::Error> {
    let preview_width = crate::layout::preview_content_width(WINDOW_WIDTH);
    let node_hits = katana_ui_core_storybook::UiTreeSurfaceHost::new(scene.theme.clone())
        .document_node_hits(
            scene.tree.root(),
            katana_ui_core_storybook::UiTreeRenderArea {
                x: 0,
                y: 0,
                width: preview_width,
                height: scene.content_height.ceil().max(1.0) as usize,
                scroll_y: 0.0,
            },
        );
    let (document_x, document_y) = node_hits
        .iter()
        .filter(|hit| hit.rect.width > 0 && hit.rect.height > 0)
        .map(|hit| {
            let (x, y) = hit.rect.center_point();
            (x, y)
        })
        .next()
        .ok_or_else(|| std::io::Error::other("missing plain block target"))?;
    let scroll_y = (document_y - 120.0).max(0.0);
    let area = StorybookPreviewArea::for_window(WINDOW_WIDTH, WINDOW_HEIGHT, scroll_y);
    let (x, y) = area.canvas_point_for_document_point(document_x, document_y);
    Ok(PointerHit {
        pointer: StorybookPointer::new(x, y, StorybookMouseButton::Left),
        scroll_y,
    })
}
