use super::*;

pub(super) fn rendered_toggle_track_canvas_point(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    height: usize,
) -> (f32, f32) {
    rendered_toggle_track_canvas_point_at_scale(fixtures, interaction, height, 1.0)
}

pub(super) fn rendered_toggle_track_canvas_point_at_scale(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    height: usize,
    scale: f32,
) -> (f32, f32) {
    let canvas = rendered_sidebar_canvas(fixtures, interaction, height, scale);
    let Some((local_x, local_y)) = rendered_toggle_track_center(&canvas) else {
        return missing_canvas_point("rendered KUC toggle track not found".to_string());
    };
    (
        sidebar_content_x() as f32 + local_x,
        SIDEBAR_CONTENT_INSET as f32 + local_y,
    )
}

pub(super) fn rendered_sidebar_canvas(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    height: usize,
    scale: f32,
) -> Canvas {
    let content_height = sidebar_content_height(height);
    let content_width = sidebar_content_width();
    let tree = StorybookSidebar::render(StorybookSidebarRequest {
        fixtures,
        selected_index: 0,
        scene: None,
        dark: true,
        interaction,
        typography: ViewerTypographyConfig::default(),
        file_tree_state: FileTreeState::default(),
        settings_state: &Default::default(),
        width: content_width,
        height: content_height,
        preview_width: content_width,
        preview_height: content_height,
        scroll: StorybookSidebarScroll::default(),
    });
    let mut canvas = Canvas::new_scaled(content_width, content_height, scale, 0);
    render_ui_tree_for_theme_flag(
        &mut canvas,
        tree.root(),
        SurfaceArea {
            x: 0,
            y: 0,
            width: content_width,
            height: content_height,
            scroll_y: 0.0,
        },
        true,
    );
    canvas
}

pub(super) fn rendered_host_action_canvas_point(
    fixtures: &[StorybookFixture],
    interaction: &ViewerInteractionConfig,
    height: usize,
    accepts: impl Fn(&UiHostActionPlan) -> bool,
) -> (f32, f32) {
    let content_height = sidebar_content_height(height);
    let content_width = sidebar_content_width();
    let tree = StorybookSidebar::render(StorybookSidebarRequest {
        fixtures,
        selected_index: 0,
        scene: None,
        dark: true,
        interaction,
        typography: ViewerTypographyConfig::default(),
        file_tree_state: FileTreeState::default(),
        settings_state: &Default::default(),
        width: content_width,
        height: content_height,
        preview_width: content_width,
        preview_height: content_height,
        scroll: StorybookSidebarScroll::default(),
    });
    let host = UiTreeStorybookHost::new(ThemeSnapshot::dark());
    let Some(hit) = host
        .host_action_hits(
            tree.root(),
            SurfaceArea {
                x: 0,
                y: 0,
                width: content_width,
                height: content_height,
                scroll_y: 0.0,
            },
        )
        .into_iter()
        .find(|hit| accepts(&hit.action))
    else {
        return missing_canvas_point("rendered KUC host action rect missing".to_string());
    };
    let (local_x, local_y) = hit.center_point();
    (
        sidebar_content_x() as f32 + local_x,
        SIDEBAR_CONTENT_INSET as f32 + local_y,
    )
}
