use super::*;

#[test]
fn scaled_logical_frame_is_presented_at_window_buffer_size() {
    let frame = StorybookFrameCache::new(Canvas::new_scaled(1440, 920, 2.0, 0x111111));

    let presented = StorybookWindow::presented_frame(&frame, 1440, 920);

    assert_eq!(1440, presented.width());
    assert_eq!(920, presented.height());
    assert_eq!(1440, presented.logical_width());
    assert_eq!(920, presented.logical_height());
}

#[test]
fn interactive_window_default_scale_keeps_sidebar_at_logical_size() {
    let expected = if cfg!(target_os = "macos") { 2.0 } else { 1.0 };
    assert_eq!(expected, default_storybook_scale_factor());
}

#[test]
fn narrow_interactive_window_keeps_render_buffer_matched_to_window() {
    let (width, height) = render_size_for_window(816, 518);

    assert_eq!((816, 518), (width, height));
    assert_eq!(
        284,
        preview_content_width(width),
        "host buffer must not be silently upscaled and then stretched back into a smaller OS window"
    );
    assert_eq!(410, preview_viewport_height(height));
}

#[test]
fn narrow_interactive_window_opens_at_readable_size() {
    let (width, height) = interactive_window_size(816, 518);

    assert_eq!((816, 518), (width, height));
}

#[test]
fn resized_window_uses_fitted_presented_frame() {
    let frame = StorybookFrameCache::new(Canvas::new_scaled(1440, 920, 2.0, 0x111111));

    let presented = StorybookWindow::presented_frame(&frame, 1280, 900);

    assert_eq!(1280, presented.width());
    assert_eq!(900, presented.height());
    assert_eq!(1280, presented.logical_width());
    assert_eq!(900, presented.logical_height());
}

#[test]
fn scaled_logical_frame_buffer_is_presented_through_kuc_at_window_buffer_size() {
    let frame = StorybookFrameCache::new(Canvas::new_scaled(1440, 920, 2.0, 0x111111));

    let presented = StorybookWindow::presented_frame_buffer(&frame, 1440, 920);

    assert_ne!(frame.pixels().as_ptr(), presented.pixels().as_ptr());
    assert_eq!(1440, presented.width());
    assert_eq!(920, presented.height());
    assert_eq!(1440, presented.logical_width());
    assert_eq!(920, presented.logical_height());
}

#[test]
fn resized_window_still_uses_owned_fitted_presented_frame() {
    let frame = StorybookFrameCache::new(Canvas::new_scaled(1440, 920, 2.0, 0x111111));

    let presented = StorybookWindow::presented_frame_buffer(&frame, 1280, 900);

    assert_ne!(frame.pixels().as_ptr(), presented.pixels().as_ptr());
    assert_eq!(1280, presented.width());
    assert_eq!(900, presented.height());
}
