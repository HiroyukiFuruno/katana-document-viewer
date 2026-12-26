use super::{
    KATANA_ACTIVITY_RAIL_WIDTH, PREVIEW_CONTENT_INSET, SIDEBAR_CONTENT_INSET, SIDEBAR_WIDTH,
    STATUS_BAR_HEIGHT, STORYBOOK_FILE_TREE_PANEL_WIDTH, StorybookPreviewArea, preview_status_y,
    sidebar_content_local_x, sidebar_content_local_y, sidebar_content_width, sidebar_content_x,
};

#[test]
fn sidebar_local_coordinates_floor_like_kuc_window_normalizer() {
    assert_eq!(
        Some(0),
        sidebar_content_local_x(sidebar_content_x() as f32 + 0.99)
    );
    assert_eq!(
        Some(0),
        sidebar_content_local_y(SIDEBAR_CONTENT_INSET as f32 + 0.99, 900)
    );
}

#[test]
fn preview_area_maps_canvas_and_document_coordinates_from_one_contract() {
    let area = StorybookPreviewArea::for_window(1000, 900, 120.0);
    let (canvas_x, canvas_y) = area.canvas_point_for_document_point(24.0, 180.0);

    assert_eq!(
        SIDEBAR_WIDTH as f32 + PREVIEW_CONTENT_INSET as f32 + 24.0,
        canvas_x
    );
    assert_eq!(44.0 + PREVIEW_CONTENT_INSET as f32 + 60.0, canvas_y);
    assert_eq!(Some((24.0, 180.0)), area.document_point(canvas_x, canvas_y));
}

#[test]
fn preview_area_reserves_status_bar_at_bottom() {
    let area = StorybookPreviewArea::for_window(1280, 900, 0.0);
    let status_y = preview_status_y(900);

    assert_eq!(
        900 - 44 - PREVIEW_CONTENT_INSET * 2 - STATUS_BAR_HEIGHT,
        area.height
    );
    assert!(
        area.y + area.height < status_y,
        "status line must be outside the scrollable preview area"
    );
}

#[test]
fn sidebar_width_keeps_large_window_menu_readable() {
    let window_width = 2048;

    assert_eq!(
        500, SIDEBAR_WIDTH,
        "Storybook sidebar must keep FileTree and settings readable on desktop windows"
    );
    assert!(
        SIDEBAR_WIDTH * 100 >= window_width * 24,
        "sidebar must not collapse below the readable desktop menu ratio"
    );
}

#[test]
fn sidebar_content_starts_after_activity_rail() {
    assert_eq!(
        KATANA_ACTIVITY_RAIL_WIDTH + SIDEBAR_CONTENT_INSET,
        sidebar_content_x(),
        "FileTree/Settings content must not occupy the Katana activity rail"
    );
    assert_eq!(
        STORYBOOK_FILE_TREE_PANEL_WIDTH - SIDEBAR_CONTENT_INSET * 2,
        sidebar_content_width()
    );
    assert_eq!(
        None,
        sidebar_content_local_x((KATANA_ACTIVITY_RAIL_WIDTH / 2) as f32),
        "activity rail clicks must not be treated as FileTree/Settings clicks"
    );
}

#[test]
fn preview_content_width_tracks_window_host_width() {
    assert_eq!(
        1516,
        super::preview_content_width(2048),
        "Storybook must pass the full preview host width to KUC so all Markdown block rows can track resize"
    );
    assert_eq!(
        748,
        super::preview_content_width(1280),
        "Storybook must not keep Markdown content at a fixed split-panel width after resize"
    );
}
