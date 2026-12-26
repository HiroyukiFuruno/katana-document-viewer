use super::{StorybookFrameCache, StorybookPointerPosition, StorybookSidebarInteractionCache};
use crate::canvas::Canvas;
use crate::frame::PreviewScrollRedraw;
use crate::sidebar::StorybookSidebarScroll;
use crate::sidebar_hit::SidebarInteraction;
use crate::sidebar_settings_state::StorybookSettingsState;
use crate::window::window_sidebar_frame_cache::{
    StorybookSidebarFrameCacheKey, StorybookSidebarFrameCacheKeyInput,
};
use katana_document_viewer::{ViewerInteractionConfig, ViewerTypographyConfig};
use katana_ui_core::molecule::FileTreeState;
use katana_ui_core_storybook::StorybookPresentation;

#[test]
fn frame_cache_matches_logical_size_for_scaled_canvas() {
    let canvas = Canvas::new_scaled(320, 240, 2.0, 0);
    let cache = StorybookFrameCache::new(canvas);

    assert!(cache.matches(320, 240));
    assert!(!cache.matches(640, 480));
    assert_eq!(640, cache.canvas().width());
    assert_eq!(480, cache.canvas().height());
}

#[test]
fn frame_cache_scaled_match_rejects_same_logical_size_with_different_scale() {
    let cache = StorybookFrameCache::new(Canvas::new(320, 240, 0));

    assert!(cache.matches(320, 240));
    assert!(cache.matches_scaled(320, 240, 1.0));
    assert!(!cache.matches_scaled(320, 240, 2.0));
}

#[test]
fn full_scroll_band_replaces_presented_region_without_stale_pixels() {
    let mut cache = StorybookFrameCache::new(Canvas::new_scaled(8, 6, 2.0, 0x112233));
    let _ = cache.presented_frame(8, 6);
    cache
        .canvas_mut_preserving_presented()
        .fill_rect(0, 0, 8, 6, 0x445566);

    assert!(cache.update_presented_scroll_region(
        8,
        6,
        PreviewScrollRedraw {
            area_x: 0,
            area_y: 0,
            area_width: 8,
            content_height: 6,
            logical_delta_y: 6,
            band_y: 0,
            band_height: 6,
        },
    ));

    let expected = StorybookPresentation::present_frame_for_window(cache.canvas(), 8, 6, 0);
    assert_eq!(expected.pixels(), cache.presented_frame(8, 6).pixels());
}

#[test]
fn sidebar_interaction_cache_rejects_stale_surface_key_and_width() {
    let pointer = StorybookPointerPosition::new(18.0, 42.0);
    let key = sidebar_cache_key(260, 900, true);
    let cache = StorybookSidebarInteractionCache::new(
        pointer,
        260,
        900,
        key.clone(),
        SidebarInteraction::default(),
    );

    assert!(
        cache.interaction_for(pointer, 260, 900, &key).is_some(),
        "same rendered surface must reuse the last KUC interaction"
    );
    assert!(
        cache
            .interaction_for(pointer, 260, 900, &sidebar_cache_key(260, 900, false))
            .is_none(),
        "theme/state changes must not reuse a stale KUC interaction"
    );
    assert!(
        cache.interaction_for(pointer, 320, 900, &key).is_none(),
        "window width changes must not reuse a stale KUC interaction"
    );
}

fn sidebar_cache_key(width: usize, height: usize, dark: bool) -> StorybookSidebarFrameCacheKey {
    StorybookSidebarFrameCacheKey::new(StorybookSidebarFrameCacheKeyInput {
        width,
        height,
        selected_index: 0,
        scroll: StorybookSidebarScroll::default(),
        file_tree_state: FileTreeState::default(),
        settings_state: StorybookSettingsState::default(),
        dark,
        interaction: ViewerInteractionConfig::default(),
        typography: ViewerTypographyConfig::default(),
        scene: None,
    })
}
